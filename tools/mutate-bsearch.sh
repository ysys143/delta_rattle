#!/bin/bash
# VM에서 실행: bsearch 변이 시험. 각 변이는 mywork/mN 패키지(크레이트 이름은 bsearch 유지)로 만든다.
cd ~/rattle-bazel/rattle
SRC=mywork/bsearch
run() {  # 이름 설명 sed식 [파일=src/lib.rt]
  local n="$1" desc="$2" expr="$3" file="${4:-src/lib.rt}"
  rm -rf mywork/$n; cp -r $SRC mywork/$n
  if [ -n "$expr" ]; then sed -i "$expr" mywork/$n/$file; fi
  local changed; changed=$(diff -r $SRC mywork/$n | grep -c '^[<>]')
  timeout 300 bazel build //mywork/$n:bsearch > ~/mut_$n.log 2>&1; local ec=$?
  printf '%-4s exit=%s 변경줄=%s | %s\n' "$n" "$ec" "$changed" "$desc"
  if [ $ec -ne 0 ]; then grep -E '^error' ~/mut_$n.log | head -1 | cut -c1-160 | sed 's/^/       /'; grep -E '^    goal' ~/mut_$n.log | head -2 | cut -c1-200 | sed 's/^/       /'; fi
}
run m0 "대조군: 변경 없음 (통과해야 함)" ""
run m1 "low = mid+1 -> low = mid" 's/low = mid + 1;/low = mid;/'
run m2 "비교 방향 반전: value < key -> value > key" 's/value < key/value > key/'
run m3 "찾은 위치를 하나 어긋나게: Some(mid) -> Some(mid + 1)" 's/return Some(mid);/return Some(mid + 1);/'
run m4 "high = mid -> high = mid + 1 (구간이 줄지 않을 수 있음)" 's/high = mid;/high = mid + 1;/'
run m5 "requires Sorted 줄 삭제 (정렬 가정 제거)" '/requires { specs.Sorted items.now }/d'
run m6 "high 초기값을 len+1로" 's/let mut high = items.len();/let mut high = items.len() + 1;/'
run m7 "중간값 식을 (low+high)/2로 (동치 변형, 통과 예상)" 's|low + (high - low) / 2|(low + high) / 2|'
