#!/bin/bash
# VM에서 실행: 완성된 hexcodec 구현(워크트리 W)에 결함을 주입해 (단위 테스트, 증명 빌드) 결과를 본다.
# 사용법: inject.sh W 이름 'sed식' [대상파일=src/lib.rt]
#   W      A, B, C 중 하나
#   이름   변이 이름(패키지 폴더 inj_<이름>)
set -u
W="$1"; N="$2"; EXPR="$3"; F="${4:-src/lib.rt}"
BASE=~/wt/$W/rattle
cd "$BASE/mywork" || exit 2
rm -rf "inj_$N"; cp -r hexcodec "inj_$N"
cp "inj_$N/$F" "/tmp/inj_$N.before"
sed -i "$EXPR" "inj_$N/$F"
changed=$(diff "/tmp/inj_$N.before" "inj_$N/$F" | grep -c '^[<>]')
cd "$BASE"
timeout 480 bazel test "//mywork/inj_$N:hexcodec_test" --test_output=errors > ~/inj_${W}_${N}.test.log 2>&1; tec=$?
timeout 480 bazel build "//mywork/inj_$N:hexcodec" > ~/inj_${W}_${N}.build.log 2>&1; bec=$?
printf '[%s/%s] 변경줄=%s | 단위 테스트 exit=%s | 증명 빌드 exit=%s\n' "$W" "$N" "$changed" "$tec" "$bec"
if [ "$changed" = "0" ]; then echo "     (경고: sed가 아무것도 바꾸지 않음)"; fi
if [ $tec -ne 0 ]; then grep -E "FAILED|panicked|assert" ~/inj_${W}_${N}.test.log | head -2 | cut -c1-150 | sed 's/^/     테스트: /'; fi
if [ $bec -ne 0 ]; then
  grep -E '^error' ~/inj_${W}_${N}.build.log | head -1 | cut -c1-150 | sed 's/^/     빌드: /'
  grep -E '^    goal' ~/inj_${W}_${N}.build.log | head -2 | cut -c1-150 | sed 's/^/     목표: /'
fi
