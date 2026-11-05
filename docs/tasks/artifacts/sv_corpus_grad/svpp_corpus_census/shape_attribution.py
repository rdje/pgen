#!/usr/bin/env python3
"""shape_attribution.py --a OLD --b NEW --profile P --files LIST --out TSV [--jobs N] — names, per file, what a release's tree change IS (SV-CORPUS-GRAD.13c.2v.22).
Reads each file under both probes and classes it with `declared_deltas.classify`: same | end_layout | default_group | moved, or verdict_fail_to_pass / verdict_pass_to_fail /
both_refuse. Writes the rows that are not same / both_refuse, and prints one `SHAPE-ATTRIBUTION:` line. Run from the repo root."""
import argparse, concurrent.futures as cf, json, os, subprocess, sys, tempfile
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
from declared_deltas import classify
FAMILY = "systemverilog_preprocessor"
def dump(probe, path, prof, tmp):
    out = os.path.join(tmp, "t.json")
    p = subprocess.run([probe, "--parse-dump-ast", FAMILY, path, out, "--profile", prof], capture_output=True, timeout=900)
    if p.returncode != 0: return None
    with open(out, errors="surrogateescape") as f: return json.load(f)
def one(a):
    probe_a, probe_b, prof, path = a
    with tempfile.TemporaryDirectory(dir=TMP) as tmp:
        try:
            ta = dump(probe_a, path, prof, tmp); tb = dump(probe_b, path, prof, tmp)
        except Exception as e:
            return path, "error", str(e)[:120]
    if ta is None and tb is None: return path, "both_refuse", ""
    if ta is None: return path, "verdict_fail_to_pass", ""
    if tb is None: return path, "verdict_pass_to_fail", ""
    return path, classify(ta, tb), ""
ap = argparse.ArgumentParser()
ap.add_argument("--a", required=True); ap.add_argument("--b", required=True); ap.add_argument("--profile", required=True); ap.add_argument("--files", required=True)
ap.add_argument("--out", required=True); ap.add_argument("--jobs", type=int, default=6)
args = ap.parse_args()
TMP = os.path.join(os.path.dirname(os.path.abspath(args.out)), "shape_tmp"); os.makedirs(TMP, exist_ok=True)
files = [l.strip() for l in open(args.files) if l.strip()]
work = [(os.path.abspath(args.a), os.path.abspath(args.b), args.profile, f) for f in files]
counts = {}
with open(args.out, "w") as out, cf.ThreadPoolExecutor(args.jobs) as ex:
    for path, cls, note in ex.map(one, work):
        counts[cls] = counts.get(cls, 0) + 1
        if cls not in ("same", "both_refuse"): out.write(f"{path}\t{cls}\t{note}\n")
print(f"SHAPE-ATTRIBUTION: profile={args.profile} files={len(files)} " + " ".join(f"{k}={v}" for k, v in sorted(counts.items())))
sys.exit(1 if counts.get("error") else 0)
