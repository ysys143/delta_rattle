#!/usr/bin/env python3
"""VM에서 실행: exprc CLI로 컴파일한 프로그램의 출력을 파이썬 독립 계산과 비교한다. 증명이 아니라 시험이다."""
import os
import random
import subprocess
import sys
import tempfile
from pathlib import Path

CLI = Path.home() / "rattle-bazel/rattle/bazel-bin/examples/exprc/cli/cli"
M = (1 << 64) - 1
OPS2 = ["add", "sub", "mul", "and", "or", "xor", "shl"]
OPS1 = ["neg", "not"]


def signed(x):
    x &= M
    return x - (1 << 64) if x >> 63 else x


def evaluate(tokens):
    st = []
    for t in tokens:
        if t in OPS1:
            x = st.pop()
            st.append((-x) & M if t == "neg" else (~x) & M)
        elif t in OPS2:
            y = st.pop(); x = st.pop()      # 오른쪽이 y (스택 위), 왼쪽이 x
            r = {"add": x + y, "sub": x - y, "mul": x * y, "and": x & y, "or": x | y,
                 "xor": x ^ y, "shl": x << (y % 64)}[t]
            st.append(r & M)
        else:
            st.append(int(t) & M)
    assert len(st) == 1
    return signed(st[0])


def gen(rng, depth):
    if depth == 0 or rng.random() < 0.25:
        pick = rng.random()
        if pick < 0.5:
            return [str(rng.randint(-5, 70))]
        if pick < 0.8:
            return [str(rng.choice([0, 1, 2, 31, 32, 62, 63, 64, 65, 127, 128, -1, -63, -64, -65]))]
        return [str(rng.randint(-(1 << 63), (1 << 63) - 1))]
    if rng.random() < 0.2:
        return gen(rng, depth - 1) + [rng.choice(OPS1)]
    return gen(rng, depth - 1) + gen(rng, depth - 1) + [rng.choice(OPS2)]


def run(tokens, tmp):
    src = " ".join(tokens)
    prog = Path(tmp) / "prog"
    with open(prog, "wb") as out:
        r = subprocess.run([str(CLI)], input=src.encode(), stdout=out, stderr=subprocess.PIPE)
    if r.returncode != 0:
        return None, f"컴파일러 exit {r.returncode}: {r.stderr[:80]!r}"
    os.chmod(prog, 0o755)
    p = subprocess.run([str(prog)], capture_output=True, timeout=10)
    return p.stdout.decode().strip(), None


def main():
    n = int(sys.argv[1]) if len(sys.argv) > 1 else 300
    rng = random.Random(20261220)
    fixed = [
        ["1", "0", "shl"], ["1", "63", "shl"], ["1", "64", "shl"], ["1", "65", "shl"], ["3", "-1", "shl"],
        ["-1", "1", "shl"], ["5", "2", "shl"], ["1", "2", "add", "7", "mul", "neg"], ["7", "3", "shl", "1", "sub"],
        ["1", "100", "shl"], ["9223372036854775807", "1", "shl"], ["-9223372036854775808", "1", "shl"],
        ["1", "-64", "shl"], ["1", "-65", "shl"], ["12345", "0", "shl", "neg", "not"],
    ]
    cases = fixed + [gen(rng, rng.randint(1, 5)) for _ in range(n)]
    bad = 0
    shl_cases = 0
    with tempfile.TemporaryDirectory() as tmp:
        for tokens in cases:
            want = evaluate(tokens)
            got, err = run(tokens, tmp)
            if "shl" in tokens:
                shl_cases += 1
            if err or got != str(want):
                bad += 1
                if bad <= 8:
                    print("불일치:", " ".join(tokens)[:120], "| 기대", want, "| 실제", got, err or "")
    print(f"총 {len(cases)}건 (shl 포함 {shl_cases}건), 불일치 {bad}건")
    sys.exit(1 if bad else 0)


main()
