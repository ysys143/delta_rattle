#!/usr/bin/env python3
"""VM에서 실행: exprc의 Shl 구현을 일부러 망가뜨려 증명이 거부하는지 본다. 각 변이 뒤 ~/exprc-shl-final로 복원한다."""
import re
import shutil
import subprocess
from pathlib import Path

ROOT = Path.home() / "rattle-bazel/rattle/examples/exprc"
FINAL = Path.home() / "exprc-shl-final"

MUTS = [
    ("m1", "인코딩의 /digit를 4에서 5로 (shl이 아니라 shr)", "src/assembler.rt",
     "0xD3, mod_rm(4, number(r))", "0xD3, mod_rm(5, number(r))"),
    ("m2", "opcode를 D3에서 D1로 (CL 대신 1비트)", "src/assembler.rt",
     "REX_W, 0xD3,", "REX_W, 0xD1,"),
    ("m3", "Shl 연산자에 Neg 명령을 배정", "src/evaluate.rt",
     "BinOp::Shl => Shl(Rax),", "BinOp::Shl => Neg(Rax),"),
    ("m4", "Shl 연산자에 Add 명령을 배정", "src/evaluate.rt",
     "BinOp::Shl => Shl(Rax),", "BinOp::Shl => Alu(AluOp::Add, Rax, Rcx),"),
    ("m5", "Rust 평가의 카운트를 y % 64에서 y % 32로", "src/expr.rt",
     "BinOp::Shl => x << (y % 64),", "BinOp::Shl => x << (y % 32),"),
    ("m6", "쌍둥이 사양의 카운트를 % 64에서 % 63으로", "specs/Twins.antt",
     "BinOp-eval Shl x y = x <<< (BitVec.toNat y % 64)", "BinOp-eval Shl x y = x <<< (BitVec.toNat y % 63)"),
    ("m7", "shl_sets 명령 의미의 카운트를 % 64에서 % 63으로", "proofs/Machine/Instructions.antt",
     "Sets (x86.shl r) r (get before.gpr r <<< (BitVec.toNat (get before.gpr Gpr.rcx) % 64))",
     "Sets (x86.shl r) r (get before.gpr r <<< (BitVec.toNat (get before.gpr Gpr.rcx) % 63))"),
]


def build():
    log = Path.home() / "mutshl.log"
    with open(log, "w") as out:
        r = subprocess.run(["bash", "-c", "cd ~/rattle-bazel/rattle && timeout 500 bazel build //examples/exprc/cli"],
                           stdout=out, stderr=subprocess.STDOUT)
    return r.returncode, log.read_text(encoding="utf-8", errors="ignore")


def restore(rel):
    shutil.copy2(FINAL / rel, ROOT / rel)


print("대조군: 완성본 그대로 빌드")
ec, _ = build()
print(f"  exit={ec}")
for name, desc, rel, old, new in MUTS:
    p = ROOT / rel
    t = p.read_text(encoding="utf-8")
    n = t.count(old)
    if n != 1:
        print(f"{name} [건너뜀] 대상이 {n}번 나옴: {desc}")
        continue
    p.write_text(t.replace(old, new), encoding="utf-8")
    try:
        ec, log = build()
    finally:
        restore(rel)
    first = ""
    m = re.search(r"\nerror[^\n]*", log)
    if m:
        first = m.group(0).strip()[:150]
    loc = re.search(r"-->\s+([^\n]+)", log)
    print(f"{name} exit={ec} | {desc}")
    if ec != 0:
        print(f"     {first}")
        if loc:
            print(f"     위치 {loc.group(1)[:110]}")
ec, _ = build()
same = subprocess.run(["diff", "-r", str(ROOT), str(FINAL)], capture_output=True, text=True).stdout.strip()
print(f"복원 후 재빌드 exit={ec}, 완성본과 차이: {'없음' if not same else same[:200]}")
