#!/usr/bin/env python3
"""JOINED-SAMPLE-REFUSAL: which generated sample makes a seed's joined file a text the parser refuses?

SV-CORPUS-GRAD.13c.2v.52 (svpp release 1.0.21, the stop of its second chain).

THE QUESTION. `closed_loop_stress.py` has the generator write a seed's samples and parse each one alone. The pipeline
also writes them into one file, a line end after each (`seedN.json.txt`), and the release chain reads that file as ONE
text: the `joined_samples_<profile>` steps parse it, the round trip rebuilds it from its tree. A joined file that is
refused, where every sample was accepted alone, holds a sample whose reading changed once other samples stood around
it. This tool names that sample and the fewest samples before it that are needed.

WHAT IT DOES. It has the pipeline write the seed again, with the samples one by one (`--stimuli-corpus-json`), and
checks that they join to the file under question (`--joined`, when given). The probe's refusal names a byte: the
sample holding it is K. Then it removes samples before K while the probe still refuses what is left followed by K
(delta debugging), and writes what it found into `--out`:
  sample_K.txt       the sample the refusal is in
  needed_I.txt       each sample before it that the refusal needs
  reduced.txt        those samples and K, joined as the pipeline joins them: the smallest file of this seed that is refused
and one line:
  JOINED-SAMPLE-REFUSAL: profile=P seed=N samples=S position=B sample=K alone=accepted|refused needs=[I, ...] reduced_bytes=R
A joined file the probe accepts prints `JOINED-SAMPLE-REFUSAL: profile=P seed=N samples=S refused=0`.

WHAT IT DOES NOT SAY. Why the reading changed. Read `reduced.txt` with the probe (`--parse-dump-ast-pretty` on the part
before the refusal's position shows which item took the lines) and write the smallest text of the same shape by hand:
the samples are long and most of each is beside the point.

USAGE (from the repository root; the probe and the pipeline must carry the grammar's parser)
  joined_sample_refusal.py --bin AST_PIPELINE --probe PROBE --grammar G.ebnf --profile P --seed N --out FRESH_DIR
                           [--count 4000] [--max-depth 48] [--joined seedN.json.txt]
  joined_sample_refusal.py --self-test

EXIT 0 the joined file is accepted; 1 it is refused and the sample is named; 2 an input is missing, the output directory
exists, the pipeline failed, or the samples do not join to `--joined`.
"""
import argparse
import json
import os
import re
import subprocess
import sys


def join(samples):
    """A seed's samples as the pipeline writes them into one file: each followed by a line end."""
    return "".join(sample + "\n" for sample in samples)


def reduce_prefix(prefix, still_refused):
    """The fewest of `prefix` (indices, in order) for which `still_refused(kept)` holds: delta debugging.

    `still_refused(prefix)` must hold on entry. The result is 1-minimal: no single index can be removed."""
    parts = 2
    while len(prefix) >= 2:
        size = max(1, len(prefix) // parts)
        chunks = [prefix[i:i + size] for i in range(0, len(prefix), size)]
        for chunk in chunks:
            dropped = set(chunk)
            rest = [i for i in prefix if i not in dropped]
            if still_refused(rest):
                prefix, parts = rest, max(parts - 1, 2)
                break
        else:
            if size == 1:
                break
            parts = min(parts * 2, len(prefix))
    if len(prefix) == 1 and still_refused([]):
        prefix = []
    return prefix


def self_test():
    passed = failures = 0

    def check(name, got, want):
        nonlocal passed, failures
        ok = got == want
        passed += ok
        failures += not ok
        print(f"  {'PASS' if ok else 'FAIL'}  {name}" + ("" if ok else f": got {got!r}, wanted {want!r}"))

    check("a join puts a line end after each sample", join(["a", "b\n", ""]), "a\nb\n\n\n")
    check("two samples are needed, far apart", reduce_prefix(list(range(40)), lambda kept: 3 in kept and 31 in kept), [3, 31])
    check("one sample is needed", reduce_prefix(list(range(1213)), lambda kept: 1207 in kept), [1207])
    check("no sample before it is needed", reduce_prefix(list(range(9)), lambda kept: True), [])
    check("every sample is needed", reduce_prefix([0, 1, 2], lambda kept: kept == [0, 1, 2]), [0, 1, 2])
    print(f"JOINED-SAMPLE-REFUSAL-SELF-TEST: pass={passed} fail={failures}")
    return 1 if failures else 0


def main():
    if "--self-test" in sys.argv[1:]:
        return self_test()
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--bin", required=True, help="the ast_pipeline that wrote the seed")
    ap.add_argument("--probe", required=True, help="the parseability_probe that refuses the joined file")
    ap.add_argument("--grammar", required=True)
    ap.add_argument("--profile", required=True)
    ap.add_argument("--seed", required=True)
    ap.add_argument("--count", default="4000")
    ap.add_argument("--max-depth", default="48")
    ap.add_argument("--joined", help="the joined file under question: the samples written here must join to it")
    ap.add_argument("--out", required=True, help="a fresh directory")
    a = ap.parse_args()
    for path in (a.bin, a.probe, a.grammar) + ((a.joined,) if a.joined else ()):
        if not os.path.isfile(path):
            print(f"joined_sample_refusal: no such file {path}", file=sys.stderr)
            return 2
    if os.path.exists(a.out):
        print(f"joined_sample_refusal: {a.out} exists: give a fresh directory", file=sys.stderr)
        return 2
    os.makedirs(a.out)
    family = os.path.splitext(os.path.basename(a.grammar))[0]
    bundle = os.path.join(a.out, f"seed{a.seed}.corpus.json")
    report = os.path.join(a.out, f"seed{a.seed}.json")
    r = subprocess.run([a.bin, a.grammar, "--generate-stimuli", "--count", a.count, "--seed", a.seed, "--grammar-profile", a.profile,
                        "--max-depth", a.max_depth, "--validate-parseability", "--enforce-word-boundary-spacing",
                        "--parseability-report-json", report, "--output", report + ".txt", "--stimuli-corpus-json", bundle],
                       capture_output=True, text=True)
    if r.returncode:
        print(f"joined_sample_refusal: the pipeline exited {r.returncode}: {r.stderr[-300:]}", file=sys.stderr)
        return 2
    samples = [row["sample"] for row in json.load(open(bundle))["samples"]]
    joined = join(samples).encode("utf-8")
    if a.joined and open(a.joined, "rb").read() != joined:
        print(f"joined_sample_refusal: the samples written here do not join to {a.joined} (another grammar, pipeline, count or depth)", file=sys.stderr)
        return 2
    trial = os.path.join(a.out, "trial.txt")

    def refusal(parts):
        """The byte the probe's refusal names for these samples joined, or None where it accepts them."""
        open(trial, "wb").write(join(parts).encode("utf-8"))
        run = subprocess.run([a.probe, "--parse", family, trial, "--profile", a.profile], capture_output=True, text=True)
        if run.returncode == 0:
            return None
        at = re.search(r"at position (\d+)", run.stdout + run.stderr)
        return int(at.group(1)) if at else 0

    head = f"JOINED-SAMPLE-REFUSAL: profile={a.profile} seed={a.seed} samples={len(samples)}"
    position = refusal(samples)
    if position is None:
        os.remove(trial)
        print(f"{head} refused=0")
        return 0
    start, k = 0, len(samples) - 1
    for index, sample in enumerate(samples):
        size = len(sample.encode("utf-8")) + 1
        if start <= position < start + size:
            k = index
            break
        start += size
    alone = "accepted" if refusal([samples[k]]) is None else "refused"
    needs = [] if alone == "refused" else reduce_prefix(list(range(k)), lambda kept: refusal([samples[i] for i in kept] + [samples[k]]) is not None)
    os.remove(trial)
    open(os.path.join(a.out, f"sample_{k}.txt"), "wb").write(samples[k].encode("utf-8"))
    for index in needs:
        open(os.path.join(a.out, f"needed_{index}.txt"), "wb").write(samples[index].encode("utf-8"))
    reduced = join([samples[i] for i in needs] + [samples[k]]).encode("utf-8")
    open(os.path.join(a.out, "reduced.txt"), "wb").write(reduced)
    print(f"{head} position={position} sample={k} alone={alone} needs={needs} reduced_bytes={len(reduced)}")
    return 1


if __name__ == "__main__":
    sys.exit(main())
