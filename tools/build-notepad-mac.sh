#!/bin/bash
# 맥 서드파티 포트(xymoxy)로 메모장 앱을 x86-64 Linux 실행 파일로 교차 컴파일한다. 증명 없는 빌드(--unproved)다.
# 샌드박스(네트워크 차단, 쓰기는 작업 폴더만) 안에서 실행한다. 사용법: build-notepad-mac.sh [추가 rattle 옵션...]
set -eu
H="$HOME/.local/share/rattle-xymoxy"
W="$H/work"
REPO="$W/repo"                       # 포트 소스 복사본(쓰기 가능), build/rattle과 libantt_facade.dylib 포함
KER="$HOME/.local/share/keratine-src" # https://github.com/benelog/keratine (읽기만 한다)
APP="$(cd "$(dirname "$0")/.." && pwd)/apps/notepad"
OUT="$W/notepad"
SB="$HOME/.local/share/rattle-sandbox/mac.sb"
mkdir -p "$OUT"
cd "$REPO/rattle"
exec sandbox-exec -f "$SB" ../build/rattle build --unproved --target x86_64-linux \
  --crate-name notepad --output "$OUT/notepad" --threads 8 \
  --library-crates core,os,access,heap,global,alloc,std \
  core=library/core/src/lib.rt \
  os=library/os/src/lib.rt,core \
  global=library/global/src/lib.rt,core \
  access=library/access/src/lib.rt,core,os \
  alloc=library/alloc/src/lib.rt,core,global \
  heap=library/heap/src/lib.rt,core,os,access,alloc \
  std=library/std/src/lib.rt,core,os,access,heap,global,alloc \
  kera_time="$KER/kera-time/src/lib.rs",core,std \
  kera_json="$KER/kera-json/src/lib.rs",core,std \
  kera_hpack="$KER/kera-hpack/src/lib.rs",core,std \
  kera_log="$KER/kera-log/src/lib.rs",core,std,kera_time \
  kera_h2="$KER/kera-h2/src/lib.rs",core,std,kera_hpack \
  keratine="$KER/keratine-core/src/lib.rs",core,std,kera_h2,kera_json,kera_log,kera_time \
  notepad="$APP/src/main.rs",core,std,kera_json,keratine \
  "$@"
