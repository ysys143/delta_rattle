# 단계 C: Rattle 단독 시험 보고

작성 시각 2026-12-20 14:05Z. 상류 커밋은 `3237c1496bb7566637d2bacf51c67d8c984d4e56`이다.

## 환경
- Linux: GCP `rattle-bootstrap`(n2d-standard-16, AMD EPYC 7B13, AVX2). 서드파티 `mikamika06/rattleup` 툴체인을 `~/.rattle`에 설치했다.
- Mac: Apple Silicon. 서드파티 `xymoxy/rattle` v0.1.3 포트를 `sandbox-exec` 안에서 실행했다.
- 두 바이너리 모두 서드파티 산출물이다. 출처는 단계 B의 대조 빌드가 끝나기 전까지 미확인이다.

## Linux 결과
- hello: `rattle-run`이 증명 없이 실행되면 "this build checks no proof, so no theorem covers it" 안내를 출력한다. `--proved`는 출력 없이 통과한다.
- `importing` 예제(`ensures { result ≡ fifty.left 8 }`, 즉 42)를 원본 그대로 돌렸다.
  - `--proved`: exit 42, 증명 출력 없음.
  - `--unproved`: exit 42, 위 안내 출력.
- 같은 예제에서 `Shelf::<50>::spare(8)`을 `spare(9)`로 바꿨다.
  - `--proved`: exit 1. `error: main has goals that its tactic doesn't prove`와 반례 `known.spare.result = 41`을 출력한다.
  - `--unproved`: exit 41. 경고 없이 틀린 값을 반환한다.
- `cat` 예제: `rattle-bazel-setup` 후 `echo hello | bazel run //tests/programs/cat`이 `Checking the verdict of //tests/programs/cat:cat`을 거쳐 `hello`를 출력했다(EXIT=0).
  - 한계: 이 빌드는 `checked=take` 설정이라 논리와 표준 라이브러리의 증명은 서드파티가 기록한 결과를 받아 썼다. 라이브러리를 다시 증명한 것이 아니다.

## Mac 결과 (샌드박스 안)
- 샌드박스 자체를 먼저 시험했다. 네트워크 차단, 작업 폴더 밖 쓰기 거부, `~/.ssh` 읽기 거부, 작업 폴더 안 쓰기 허용을 각각 확인했다.
- 바이너리 해시 `ac8917c5…`와 `6cb1bdf3…`는 작성자 README 표와 일치한다. 같은 릴리스에서 온 해시라 출처 증명은 아니다.
- `rattle-macos self-test` 1~3단계 통과: hello 실행(exit 0), x86_64-linux ELF 교차 컴파일, 증명 후 서명된 arm64 Mach-O(exit 42). 4단계는 `antt` 미빌드로 건너뛰었다.
- `proved_demo`의 계약을 일부러 틀리게 해서 확인했다.
  - `add_checked(19, 24)`: 증명 거부, 반례 `known.add_checked.result = 43`, 산출 바이너리 없음.
  - `add_checked(200, 100)`: `requires` 위반으로 거부, 산출 바이너리 없음.
- 첫 시도는 무효였다. 파일 이름이 크레이트 이름이 되는데 증명 파일은 `Rattle.proved_demo`를 참조해서 이름 불일치 오류가 났다. 파일명을 `proved_demo.rt`로 두고 폴더만 나눠 다시 실행한 결과만 위에 적었다.

## 한계
- Mac 포트의 arm64 백엔드는 작성자 README가 공식 검증 대상이 아니라고 밝힌다. 증명은 MIR과 계약 수준이다.
- 증명이 통과하면 출력이 없다. 실패했을 때만 메시지가 나온다.
- 상류 대비 서드파티 빌드의 동일성은 미확인이다. 단계 B에서 `rattle`의 SHA-256을 `f33002fb…`와 비교한다.

## 합격 기준 대조
- 올바른 `ensures`는 통과하고 틀린 `ensures`는 미해결 goal과 함께 실패해야 한다: Linux와 Mac 모두 충족.
- `--unproved`와 비교: Linux에서 충족.
- `cat` 예제: 충족(위 한계 포함).
- Mac 포트로 같은 항목을 샌드박스에서 실행: 충족. 단 계획이 지정한 `max` 함수 자체는 시험하지 않았다. 계약이 있는 순수 함수라는 점이 같은 `importing`(Linux)과 `proved_demo`(Mac)로 대신했고, 이 대체는 사용자가 승인했다(2026-12-20).
