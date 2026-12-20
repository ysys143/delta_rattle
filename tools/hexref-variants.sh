#!/bin/bash
# VM에서 실행: 참조 구현(증명 없음)에 결함을 주입하고 단위 테스트 결과를 본다.
cd ~/rattle-bazel/rattle/mywork
echo "=== 테스트가 실제로 몇 개 실행되나 (대조군 로그)"
grep -E "test .* ... |running|test result|PASS|passed|tests" ~/rattle-bazel/rattle/bazel-testlogs/mywork/hexref/hexref_test/test.log 2>/dev/null | head -12
variant() {  # 이름 설명 sed식
  local n="$1" desc="$2" expr="$3"
  rm -rf $n; cp -r hexref $n
  sed -i "s/hexref/$n/g" $n/BUILD.bazel
  sed -i "$expr" $n/src/lib.rt
  local ch; ch=$(diff hexref/src/lib.rt $n/src/lib.rt | grep -c '^[<>]')
  ( cd ~/rattle-bazel/rattle && timeout 300 bazel test //mywork/$n:${n}_test --test_output=errors > ~/hv_$n.log 2>&1 ); local ec=$?
  printf '%-6s 테스트 exit=%s 변경줄=%s | %s\n' "$n" "$ec" "$ch" "$desc"
  if [ $ec -ne 0 ]; then grep -E "assert|panicked|FAILED|failed" ~/hv_$n.log | head -3 | cut -c1-160 | sed 's/^/       /'; fi
}
echo "=== 변이 시험"
variant v0 "대조군: 변경 없음" 's/XXXXXXXX//'
variant v1 "인코더 off-by-one: n < 10 을 n <= 10 으로 (니블 10 경계)" 's/if n < 10 {/if n <= 10 {/'
variant v2 "디코더 off-by-one: c >= b'"'"'a'"'"' 를 c > b'"'"'a'"'"' 로 (digit a 거부)" "s/c >= b'a'/c > b'a'/"
variant v3 "시험이 잡아야 하는 결함: 'a' 오프셋을 b'b'로" "s/b'a' + (n - 10)/b'b' + (n - 10)/"
variant v4 "시험이 잡아야 하는 결함: 홀수 길이 검사 삭제" 's/if text.len() % 2 != 0 {/if false {/'
