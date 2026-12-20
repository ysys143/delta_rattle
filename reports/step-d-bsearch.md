# 단계 D: 에이전트가 쓴 이진 탐색의 계약과 증명

작성 시각 2026-12-20 14:15Z. 상류 커밋은 `3237c1496`이고, 도구는 서드파티 rattleup 빌드다.

## 산출물
- 크레이트: `crates/bsearch/` (`src/lib.rt`, `specs/Lib.antt`, `proofs/Invariants.antt`, `proofs/Lib.antt`).
- 변이 시험: `tools/mutate-bsearch.sh`. VM의 상류 체크아웃 안에서 실행한다.
- `BUILD.bazel`의 `//bazel:rules.bzl`과 `//library/std`는 상류 저장소 안에서만 유효한 라벨이다. 상류 `rattle/` 아래 `mywork/bsearch`에 놓고 `bazel build //mywork/bsearch:bsearch`로 빌드했다.

## 계약
- 함수: `search(items: &[u32], key: u32) -> Option<usize>`, `#[total]`.
- 사전조건: `specs.Sorted items.now`. 정의는 "i ≤ j이고 i, j 위치의 값이 각각 a, b이면 a ≤ b"이다.
- 사후조건 hit: `Some i`를 반환하면 `items[i]`가 `key`다.
- 사후조건 miss: `None`을 반환하면 어떤 위치에도 `key`가 없다.
- 루프 불변식(`loop-low`): `low ≤ high`, `high ≤ len`, low 왼쪽 값은 모두 key보다 작고, high 오른쪽 값은 모두 key보다 크다. 종료 측도는 `high - low`다.
- 중간값은 `low + (high - low) / 2`다.

## 증명 과정
- 손으로 쓴 증명은 없다. 기본 전술 규칙 집합만 쓴다: `(auto, append-nil, append_assoc, at_bound, has_some)`.
- 첫 빌드는 실패했다. 도구가 보고한 첫 열린 목표는 `loop-low-init`(루프 진입 시 불변식 성립)이었다.
- 규칙 집합에 `at_bound`와 `has_some`을 더하니 다음 빌드(2회째)가 통과했다. exit 0, 약 2.4초.
- 스킬 문서는 "스무 번 이상 돌릴 각오를 하라"고 했지만 이번에는 해당하지 않았다.

## 변이 시험 결과 (`tools/mutate-bsearch.sh`)
- m0 대조군(변경 없음): 통과.
- m1 `low = mid + 1`을 `low = mid`로: 거부, 목표 `loop-low-smaller`(종료).
- m2 `value < key`를 `value > key`로: 거부, 목표 `loop-low-preserved`(불변식 유지).
- m3 `Some(mid)`를 `Some(mid + 1)`로: 거부, 목표 `returns-…-clause-hit`.
- m4 `high = mid`를 `high = mid + 1`로: 거부, 목표 `loop-low-smaller`.
- m5 `requires { specs.Sorted … }` 줄 삭제: 거부, 목표 `loop-low-preserved`. 정렬 가정이 실제로 증명에 쓰인다는 증거다.
- m6 `high` 초기값을 `len + 1`로: 거부, 목표 `loop-low-init`.
- m7 중간값을 `(low + high) / 2`로: 통과. 아래 한계 참고.
- 대조군 통과와 변이 6건 거부는 증명 검사가 이 크레이트에 실제로 걸려 있다는 뜻이다.

## 한계
- 컴파일된 프로그램을 실행해 본 것은 아니다. 라이브러리 크레이트를 빌드하고 증명만 확인했다.
- 표준 라이브러리와 논리의 증명은 서드파티가 기록한 결과를 받아 썼다(`checked=take`). 이 크레이트의 증명은 변이 시험으로 검사가 걸려 있음을 확인했다.
- m7이 통과한 이유: 슬라이스 길이에 `2 * len < address_space` 범위 가정이 붙어 있어 `low + high`가 넘칠 수 없다. 고전적인 오버플로 결함을 잡아 낸 시연이 아니다.
- `#![targets("x86_64-linux")]`로 64비트 `usize`를 가정했다. 이 줄이 없으면 32비트 `usize`에서도 모든 목표가 성립해야 한다.
- 중복 키가 있을 때 어느 위치를 반환하는지는 사양이 정하지 않는다. hit이면 그 위치의 값이 key라는 것만 보장한다.
- 증명이 막힌 지점이 없어서 계획의 "막힌 지점마다 브랜치로 전략을 나눈다" 절차는 실행하지 않았다.
- 이 작업을 한 주체는 에이전트(저)이고 검토한 사람은 없다. 사양이 의도를 담았는지는 사용자 판단이 필요하다.
