# 단계 E: 검증된 컴파일러 exprc에 연산자 Shl 추가

작성 시각 2026-12-20 14:50Z. 상류 커밋은 `3237c1496bb7566637d2bacf51c67d8c984d4e56`이다. 도구는 서드파티 rattleup 빌드다.

## 무엇을 했나
- 새 연산자 `BinOp::Shl`을 추가했다. 의미는 `x << (y % 64)`(64비트, 넘치면 버림)이다.
- 기계어는 `shl rax, cl`(바이트 `48 D3 E0+r`)이다. 기존 명령 재사용이 아니라 `exprc`의 명령 집합에 새 명령 `Instr::Shl`을 더했다.
- 명령줄 토큰은 `shl`이다. 예: `echo '1 5 shl' | cli > prog` 후 `./prog`가 `32`를 출력한다(직접 실행해 확인했다). 같은 방식으로 `5 2 shl`은 20, `1 63 shl`은 -9223372036854775808, `1 64 shl`은 1이었다.
- 생성된 실행 파일에서 해당 부분의 바이트는 `48 c7 c0 01 00 00 00 | 59 | 48 d3 e0`, 곧 `mov rax, 1; pop rcx; shl rax, cl`이다.
- 변경은 14개 파일, 124줄 추가, 16줄 삭제다. 패치는 `artifacts/exprc-shl/exprc-shl.patch`(405줄, SHA-256 앞 16자 `9f0cb0ce26df02b5`)이고 상류 `rattle/examples/exprc` 위에 `git apply`로 적용한다.
- 최상위 정리(`compile`의 `Prints result (twin.interpret expr)`)를 선언한 `src/lib.rt`는 변경 목록에 없다.

## 변경이 닿은 곳
- 언어와 코드: `src/expr.rt`(연산자와 평가), `src/assembler.rt`(명령, 모델 이름, 인코딩), `src/evaluate.rt`(연산자를 명령 하나로), `cli/src/parse.rt`, `cli/src/main.rt`.
- 사양: `specs/Assembler.antt`(모델 명령 `shl`), `specs/Twins.antt`(쌍둥이 `BinOp-eval Shl x y = x <<< (BitVec.toNat y % 64)`).
- 증명: `proofs/Assembler/Decode.antt`(디코드 보조정리), `proofs/Assembler.antt`(인코딩 정확성 갈래), `proofs/Evaluate.antt`, `proofs/Evaluate/Rules.antt`, `proofs/Expr.antt`, `proofs/Machine/Rules.antt`, `proofs/Machine/Instructions.antt`.

## 증명 과정
- 기계적인 변경 14곳은 첫 빌드를 통과했다. 디코드 보조정리는 `refl`로 닫혔고 인코딩과 평가 갈래도 맞았다.
- 남은 구멍은 둘이었다. `Expr.antt`의 Rust 평가 갈래는 `min-eq_left`와 `wrapped`로 한 번에 닫혔다.
- 핵심은 `shl_sets`(시프트 명령이 레지스터를 어떻게 바꾸는지)였다. 빌드를 수십 회 돌렸고, 정확한 횟수는 세지 않았다. 빌드 한 번은 4~8초였다.
- `shl_sets`의 구조: 카운트 `k`가 0인지로 분기, 프로세서 선택(`choice (free shl)`)이 참인지로 분기, 미정의 플래그 목록을 정하는 두 조건(`64 ≤ k`이면서 칩에 해당 특성이 있음, `k ≠ 1`)으로 분기해 각각 최종 튜플을 넣었다.
- 보조정리 `shl_value`: 모델의 카운트 `field(zext(rcx))`와 `toNat rcx % 64`가 같고 `min`이 영향을 주지 않는다는 사실이다(`omega`와 `min-eq_left`).
- 백엔드에 `Wp-undefine` 같은 더 구조화된 규칙이 있었지만 다른 추상화 위에 있어서 쓰지 않았다.

## 결과
- `bazel build //examples/exprc/...`: exit 0, 7분 23초, 322 액션. 변경된 줄에서 `?`, `TODO`, `sorry`, `axiom`, `unproved`, `proved = False`를 검색했고 없었다. `BUILD` 파일 변경도 없었다.
- 실행 시험(`tools/oracle_shl.py`): 컴파일한 프로그램의 출력을 파이썬 독립 계산과 비교했다. 315건(`shl` 포함 95건, 카운트 0, 63, 64, 65, -1, -64, -65와 최대·최소값 포함)에서 불일치 0건이다.
- 시험 도구의 판별력: 기대값의 카운트를 `% 63`으로 일부러 틀리게 했더니 같은 315건 중 50건이 불일치로 나왔다.
- 변이 시험(`tools/mutate_shl.py`): 대조군은 통과했고 변이 7건은 모두 거부됐다. 복원 후 완성본과 차이가 없다.
  - m1 인코딩 `/digit` 4를 5로: 인코딩 정확성(`Assembler.antt`)에서 거부.
  - m2 opcode `D3`을 `D1`로: 같은 곳에서 거부.
  - m3 `Shl`에 `Neg` 명령 배정: 평가 갈래(`Evaluate.antt`)에서 거부.
  - m4 `Shl`에 `Add` 명령 배정: 같은 곳에서 거부.
  - m5 Rust 카운트 `% 32`: `Expr.antt`에서 거부.
  - m6 쌍둥이 카운트 `% 63`: `Expr.antt`에서 거부.
  - m7 `shl_sets`의 카운트 `% 63`: `Instructions.antt`에서 거부.

## 한계
- 증명은 x86 모델에 대한 것이다. 모델과 실제 CPU의 일치는 증명이 아니라 시험이고, 시험은 AMD EPYC 7B13 한 종류에서만 했다.
- `shl_sets`는 대상 레지스터의 값만 규정하고 플래그는 임의로 허용한다. 기존 명령(`neg`, `imul` 등)과 같은 방식이다.
- 표준 라이브러리와 논리의 증명은 서드파티가 기록한 결과를 받아 썼다(`checked=take`). `exprc` 자체의 증명은 변이 시험으로 검사가 걸려 있음을 확인했다.
- 도구 바이너리는 서드파티(rattleup 3237c1496)이고 출처는 단계 B의 대조 빌드가 끝나기 전까지 미확인이다.
- 작성한 주체는 에이전트(저)이고 검토한 사람은 없다.
- 시프트 카운트를 `y % 64`로 정한 것은 `shl rax, cl`의 동작(하위 6비트)에 맞춘 선택이다. 다른 의미(예: 64 이상이면 0)가 필요하면 사양을 바꿔야 한다.

## 합격 기준 대조
- 계획의 기준은 "`Prints result (twin.interpret expr)` 정리가 그대로 증명되는 것"이다. 최상위 정리 선언은 바뀌지 않았고 전체 빌드가 통과했다. 충족.
