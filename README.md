# delta_rattle

Anthropic의 Rattle(검증형 Rust 계열 언어)을 시험하는 작업 저장소.

저장소 이름의 delta는 처음에 함께 시험하려던 Delta(DeltaDB)를 가리킨다. Delta는 시험 대상에서 제외했다.

- 계획: Rattle 단독 -> 에이전트가 쓰는 작은 라이브러리 -> 검증된 프로그램 수정 -> 결함 주입 순으로 단계별 진행한다.
- 각 단계의 명령과 출력을 근거로 한 보고서는 `reports/` 아래에 마크다운으로 남긴다.
- Rattle은 연구 프리뷰이며 보안 감사를 받지 않았다. 신뢰할 수 없는 코드 검증이나 배포에 쓰지 않는다.

- 상류 소스 부트스트랩 대조(서드파티 바이너리 출처 확인)는 사용자 결정으로 중단했다. 서드파티 바이너리의 출처는 미확인이다.

## 라이선스
Apache License 2.0이다(`LICENSE`). 바탕이 된 Rattle(Apache-2.0)과 keratine(MIT)의 귀속은 `NOTICE`에 적었다. 최종 보고서는 `reports/final-report.md`.
