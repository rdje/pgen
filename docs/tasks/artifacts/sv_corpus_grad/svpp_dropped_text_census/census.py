#!/usr/bin/env python3
"""Which comments of a directive's line are in no string of the svpp tree.

SV-CORPUS-GRAD.13c.2v.35. Each case is one source text holding numbered block comments
(/*cN*/) in the gaps between a directive's tokens and one line comment (//eN) at a line
end. The probe dumps the tree; a marker that is in no string of the dump is source text the
tree dropped. A case the profile refuses is counted apart and judged by nothing here.

  python3 census.py --probe rust/target/release/parseability_probe [--profile sv_2017] [--work DIR] [--check]

--check exits 1 when a parsed case misses a marker (the gate form, for after the fix).
"""
import argparse
import json
import os
import re
import subprocess
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "..", ".."))

# name -> (source text, the profiles the case is read under; empty = every profile)
CASES = {
    "define_object": ("/*c1*/`define/*c2*/ FOO/*c3*/ 1/*c4*/ //e1\n", ()),
    "define_formals": ("/*c1*/`define F(a,b) a+b/*c2*/ //e1\n", ()),
    "undef": ("/*c1*/`undef/*c2*/ FOO/*c3*/ //e1\n", ()),
    "undefineall": ("/*c1*/`undefineall/*c2*/ //e1\n", ("sv_2017", "sv_2023", "sv_2023_tolerant")),
    "include_string": ("/*c1*/`include/*c2*/ \"a.svh\"/*c3*/ //e1\n", ()),
    "include_angle": ("/*c1*/`include/*c2*/ <a.svh>/*c3*/ //e1\n", ("sv_2017", "sv_2023", "sv_2023_tolerant")),
    "timescale": ("/*c1*/`timescale/*c2*/ 1ns/*c3*/ / /*c4*/ 1ps/*c5*/ //e1\n", ()),
    "default_nettype": ("/*c1*/`default_nettype/*c2*/ wire/*c3*/ //e1\n", ()),
    "celldefine": ("/*c1*/`celldefine/*c2*/ //e1\n/*c3*/`endcelldefine/*c4*/ //e2\n", ()),
    "resetall": ("/*c1*/`resetall/*c2*/ //e1\n", ()),
    "unconnected_drive": ("/*c1*/`unconnected_drive/*c2*/ pull0/*c3*/ //e1\n/*c4*/`nounconnected_drive/*c5*/ //e2\n", ()),
    "pragma": ("/*c1*/`pragma/*c2*/ foo/*c3*/ a/*c4*/=/*c5*/1/*c6*/,/*c7*/ b/*c8*/ //e1\n", ()),
    "begin_keywords": ("/*c1*/`begin_keywords/*c2*/ \"1364-2005\"/*c3*/ //e1\n/*c4*/`end_keywords/*c5*/ //e2\n", ()),
    "conditional": ("/*c1*/`ifdef/*c2*/ A/*c3*/ //e1\nx\n/*c4*/`elsif/*c5*/ B/*c6*/ //e2\ny\n/*c7*/`else/*c8*/ //e3\nz\n/*c9*/`endif/*c10*/ //e4\n", ()),
    "conditional_ifndef": ("/*c1*/`ifndef/*c2*/ A/*c3*/ //e1\n/*c4*/`endif/*c5*/ //e2\n", ()),
    "conditional_block_tail": ("`ifdef A /*c1*/\n`elsif B /*c2*/\n`else /*c3*/\n`endif /*c4*/\n", ()),
    "conditional_nested": ("`ifdef A //e1\n`ifdef B //e2\n`endif //e3\n`endif //e4\n", ()),
    "conditional_one_line": ("`ifdef A /*c1*/ x /*c2*/ `else /*c3*/ y /*c4*/ `endif /*c5*/ //e1\n", ()),
    "conditional_expression": ("/*c1*/`ifdef/*c2*/ (/*c3*/A/*c4*/&&/*c5*/!/*c6*/B/*c7*/)/*c8*/ //e1\n/*c9*/`endif/*c10*/ //e2\n", ("sv_2023", "sv_2023_tolerant")),
    "macro_usage_line": ("/*c1*/`FOO/*c2*/(/*c3*/1/*c4*/,/*c5*/2/*c6*/)/*c7*/ //e1\n", ()),
    "text_line": ("/*c1*/ assign/*c2*/ a = b;/*c3*/ //e1\n", ()),
    "blank_line": ("/*c1*/ //e1\n", ()),
}


def strings(node, out):
    if isinstance(node, str):
        out.append(node)
    elif isinstance(node, list):
        for item in node:
            strings(item, out)
    elif isinstance(node, dict):
        for item in node.values():
            strings(item, out)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--probe", required=True)
    ap.add_argument("--profile", default="sv_2017")
    ap.add_argument("--work", default=os.path.join(ROOT, "rust", "target", "svpp_dropped_text_census"))
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    probe = os.path.abspath(args.probe)
    os.makedirs(args.work, exist_ok=True)
    rows = []
    for name, (text, profiles) in CASES.items():
        if profiles and args.profile not in profiles:
            continue
        src = os.path.join(args.work, f"{name}.sv")
        dump = os.path.join(args.work, f"{name}.{args.profile}.json")
        with open(src, "w") as handle:
            handle.write(text)
        if os.path.exists(dump):
            os.remove(dump)
        run = subprocess.run(
            [probe, "--parse-dump-ast", "systemverilog_preprocessor", src, dump, "--profile", args.profile],
            capture_output=True, text=True, cwd=args.work)
        markers = re.findall(r"/\*c\d+\*/|//e\d+", text)
        if "parse_full passed" not in run.stdout + run.stderr or not os.path.exists(dump):
            rows.append((name, "refused", len(markers), None, ""))
            continue
        with open(dump) as handle:
            tree = json.load(handle)
        found = []
        strings(tree, found)
        joined = "\x00".join(found)
        missing = [marker for marker in markers if marker not in joined]
        rows.append((name, "parsed", len(markers), len(missing), " ".join(missing)))
    print(f"SVPP-DROPPED-TEXT-CENSUS: profile={args.profile} cases={len(rows)}")
    for name, verdict, total, missing, which in rows:
        print("  %-24s %-8s markers=%-3d missing=%-3s %s" % (name, verdict, total, "-" if missing is None else missing, which))
    parsed = [row for row in rows if row[1] == "parsed"]
    total_missing = sum(row[3] for row in parsed)
    print(f"SVPP-DROPPED-TEXT-CENSUS-TOTAL: profile={args.profile} parsed={len(parsed)} refused={len(rows) - len(parsed)} "
          f"markers={sum(row[2] for row in parsed)} missing={total_missing} cases_missing={sum(1 for row in parsed if row[3])}")
    # `--check` holds three things, not one: no dropped marker, every case parsed, and at least one case. A probe that refuses
    # every case reads `parsed=0 … missing=0` (met on 2026-11-11 with a wrapper that printed no verdict line): zero dropped
    # markers of zero read is not a pass.
    if args.check and (total_missing or len(parsed) != len(rows) or not rows):
        sys.exit(1)


if __name__ == "__main__":
    main()
