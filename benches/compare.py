#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = []
# ///
"""Compare roxmltree benchmarks between two git refs with interleaved runs."""

import argparse
import json
import re
import shutil
import statistics
import subprocess
import tempfile
from collections.abc import Sequence
from dataclasses import dataclass
from pathlib import Path

# Matches bencher's output: "test <name> ... bench: 1,234 ns/iter (+/- 56)"
PATTERN = re.compile(r"^test\s+(\S+)\s+\.\.\.\s+bench:\s+([\d,]+)\s+ns/iter")


@dataclass(frozen=True)
class Args:
    base: str
    head: str
    query: str
    runs: int


def parse() -> Args:
    parser = argparse.ArgumentParser(
        description="Compare benchmarks across two git refs."
    )
    parser.add_argument("base", nargs="?", default="master")
    parser.add_argument("head", nargs="?", default="HEAD")
    parser.add_argument("-f", "--filter", default="roxmltree")
    parser.add_argument("-r", "--runs", type=int, default=5)
    ns = parser.parse_args()
    runs = int(ns.runs)
    if runs < 1:
        parser.error("--runs must be >= 1")
    return Args(
        base=str(ns.base),
        head=str(ns.head),
        query=str(ns.filter),
        runs=runs,
    )


def run(
    cmd: Sequence[str], cwd: Path | None = None
) -> subprocess.CompletedProcess[str]:
    return subprocess.run(cmd, cwd=cwd, capture_output=True, text=True, check=True)


def build(tree: Path) -> Path:
    """Compile the bench target once and return its binary path from Cargo JSON."""
    res = run(
        ["cargo", "bench", "--no-run", "--message-format=json"],
        cwd=tree / "benches",
    )
    for line in res.stdout.splitlines():
        msg = json.loads(line)
        if not isinstance(msg, dict):
            continue
        target = msg.get("target")
        if not isinstance(target, dict):
            continue
        kind = target.get("kind")
        exe = msg.get("executable")
        if (
            msg.get("reason") == "compiler-artifact"
            and isinstance(kind, list)
            and "bench" in kind
            and isinstance(exe, str)
        ):
            return Path(exe)
    raise RuntimeError(f"benchmark binary not found for {tree}")


def bench(exe: Path, cwd: Path, query: str) -> dict[str, int]:
    """Run the compiled binary directly using a bencher substring filter.

    `cwd` must be `<tree>/benches` because `xml.rs` reads fixtures via relative paths.
    """
    res = run([str(exe), "--bench", query], cwd=cwd)
    results = {}
    for line in res.stdout.splitlines():
        if (match := PATTERN.match(line.strip())) is not None:
            results[match.group(1)] = int(match.group(2).replace(",", ""))
    return results


def main() -> None:
    args = parse()

    repo = Path(run(["git", "rev-parse", "--show-toplevel"]).stdout.strip())
    tmp = Path(tempfile.mkdtemp(prefix="roxmltree-bench-"))
    trees = {"base": tmp / "base", "head": tmp / "head"}
    refs = {"base": args.base, "head": args.head}
    sides = ("base", "head")

    try:
        for side in sides:
            tree = trees[side]
            ref = refs[side]
            print(f"Building {ref}...")
            run(["git", "worktree", "add", "--detach", str(tree), ref], cwd=repo)
            # Cargo.lock is gitignored so copy it so both worktrees build identical versions.
            lock = repo / "Cargo.lock"
            if lock.exists():
                shutil.copy2(lock, tree / "Cargo.lock")

        bins = {side: build(trees[side]) for side in sides}

        # Throwaway warmup
        print("Warmup...", flush=True)
        for side in sides:
            bench(bins[side], trees[side] / "benches", args.query)

        samples = {"base": {}, "head": {}}
        for i in range(1, args.runs + 1):
            # Alternate order each round
            order = sides if i % 2 == 1 else ("head", "base")
            print(f"Round {i}/{args.runs}...", flush=True)
            for side in order:
                for name, ns in bench(
                    bins[side], trees[side] / "benches", args.query
                ).items():
                    samples[side].setdefault(name, []).append(ns)

        names = sorted(set(samples["base"]) & set(samples["head"]))
        if not names:
            print("No matching benchmarks found.")
            return

        width = max(len("Benchmark"), *(len(n) for n in names))
        print(
            f"\n{'Benchmark':<{width}}  {'base med':>11}  {'head med':>11}  "
            f"{'delta':>8}  ranges (base vs head)"
        )
        for name in names:
            bs, hs = samples["base"][name], samples["head"][name]
            old, new = statistics.median(bs), statistics.median(hs)
            delta = (new - old) / old * 100
            ranges = f"[{min(bs):,}..{max(bs):,}] vs [{min(hs):,}..{max(hs):,}]"
            print(
                f"{name:<{width}}  {old:>11,.0f}  {new:>11,.0f}  "
                f"{delta:>+7.1f}%  {ranges}"
            )
    finally:
        # Always remove temp worktrees (ignore errors if setup failed partway).
        for tree in trees.values():
            subprocess.run(
                ["git", "worktree", "remove", "--force", str(tree)],
                cwd=repo,
                capture_output=True,
                text=True,
                check=False,
            )
        shutil.rmtree(tmp, ignore_errors=True)


if __name__ == "__main__":
    main()
