#!/usr/bin/env python3
"""family_generator_closure.py - leg 1 of the done bar for one grammar, read from the generator and the certificate (JSON-RFC8259.8).

For each profile the caller names (a grammar without profiles: none):
  generation   COUNT samples, each given to the family's generated parser: all accepted, no sample that could not be generated or was empty;
  coverage     every rule and every reachable branch met at least THRESHOLD times: no target left;
  certificate  for each seed, every rule proven unreachable or witnessed by an accepted parse (`fully_certified=true`), no failed parse.
Over all profiles together: a branch that one profile closes has to be reachable in another, or it is a branch of no language.

  family_generator_closure.py --pipeline BIN --grammar FILE --work DIR [--profile NAME]... [--count N] [--threshold N] [--seed N]... --out SUMMARY.json
  family_generator_closure.py --self-test

It names no grammar and no profile. The last line reads `GENERATOR-CLOSURE: OK|OPEN grammar=... targets=... refused=... certified=N/M`.
Exit 0: the summary is written, whatever it says (`closed` in it is the verdict). Exit 2: something could not be run or read.
"""
import argparse
import json
import os
import re
import subprocess
import sys

CERTIFICATE = re.compile(r"^CERTIFICATE-COVERAGE: .* total=(\d+) proof=(\d+) witness=(\d+) UNKNOWN=(\d+) fully_certified=(true|false) \(sample_parse_failures=(\d+)", re.M)


class Refusal(Exception):
    """Something this script has to read is not there: exit 2."""


def run(command, log):
    done = subprocess.run(command, capture_output=True, text=True)
    with open(log, "w", encoding="utf-8") as handle:
        handle.write(" ".join(command) + "\n" + done.stdout + done.stderr)
    if done.returncode != 0:
        raise Refusal(f"{command[0]} ended with {done.returncode} (log: {log})")
    return done.stdout + done.stderr


def load(path):
    try:
        with open(path, encoding="utf-8") as handle:
            return json.load(handle)
    except (OSError, ValueError) as error:
        raise Refusal(f"{path}: {error}")


def read_generation(gap, report):
    """One profile's numbers out of the gap report and the parse report."""
    summary, parsed = gap["summary"], report["summary"]
    return {
        "samples": parsed["attempts"],
        "accepted": parsed["accepted"],
        "refused": parsed["parser_rejections"],
        "not_generated": parsed["generation_errors"] + parsed["empty_generations"],
        "targets": len(gap["targets"]),
        "rules": summary["total_rules"],
        "rules_covered": summary["covered_rules"],
        "rules_unreachable": summary["unreachable_rules"],
        "branches": summary["total_branches"],
        "branches_unreachable": sorted(entry["branch_id"] for entry in gap["unreachable_branch_debt"]),
    }


def read_certificate(text):
    found = CERTIFICATE.findall(text)
    if len(found) != 1:
        raise Refusal(f"{len(found)} certificate lines where one was expected")
    total, proof, witness, unknown, whole, failures = found[0]
    return {"rules": int(total), "proof": int(proof), "witness": int(witness), "unknown": int(unknown), "fully_certified": whole == "true", "sample_parse_failures": int(failures)}


def judge(profiles):
    """The open points of all the profiles' readings, each as one sentence; empty when leg 1 is closed."""
    open_points = []
    for name, read in profiles.items():
        g = read["generation"]
        if g["samples"] == 0 or g["accepted"] != g["samples"]:
            open_points.append(f"{name}: {g['accepted']} of {g['samples']} generated samples accepted by the parser")
        if g["not_generated"]:
            open_points.append(f"{name}: {g['not_generated']} samples could not be generated")
        if g["targets"]:
            open_points.append(f"{name}: {g['targets']} reachable rules or branches below the threshold")
        if g["rules_covered"] + g["rules_unreachable"] != g["rules"]:
            open_points.append(f"{name}: {g['rules_covered']} of {g['rules']} rules covered")
        for seed, c in read["certificates"].items():
            if not c["fully_certified"] or c["unknown"] or c["sample_parse_failures"]:
                open_points.append(f"{name}: certificate with seed {seed}: UNKNOWN={c['unknown']} sample_parse_failures={c['sample_parse_failures']}")
    closed_everywhere = set.intersection(*(set(read["generation"]["branches_unreachable"]) for read in profiles.values())) if profiles else set()
    open_points += [f"a branch that no profile reaches: {key}" for key in sorted(closed_everywhere)]
    return open_points


def measure(options):
    stem = os.path.splitext(os.path.basename(options.grammar))[0]
    profiles = {}
    for profile in options.profile or [None]:
        name = profile or "(no profile)"
        named = ["--grammar-profile", profile] if profile else []
        base = os.path.join(options.work, f"{stem}_{profile or 'default'}")
        run([options.pipeline, options.grammar, "--generate-stimuli", "--count", str(options.count), "--seed", str(options.seed[0]), *named, "--validate-parseability",
             "--parseability-report-json", f"{base}_parse.json", "--gap-report-json", f"{base}_gap.json", "--gap-report-threshold", str(options.threshold),
             "--output", f"{base}_samples.txt"], f"{base}_generation.log")
        certificates = {}
        for seed in options.seed:
            text = run([options.pipeline, options.grammar, "--report-certificate-coverage", "--seed", str(seed), *named], f"{base}_certificate_{seed}.log")
            certificates[str(seed)] = read_certificate(text)
        profiles[name] = {"generation": read_generation(load(f"{base}_gap.json"), load(f"{base}_parse.json")), "certificates": certificates}
    open_points = judge(profiles)
    summary = {"grammar": stem, "samples_asked_per_profile": options.count, "threshold": options.threshold, "closed": not open_points, "open_points": open_points,
               "final_targets": sum(read["generation"]["targets"] for read in profiles.values()), "refused_samples": sum(read["generation"]["refused"] for read in profiles.values()),
               "certified": sum(c["fully_certified"] and not c["sample_parse_failures"] for read in profiles.values() for c in read["certificates"].values()),
               "certificates": sum(len(read["certificates"]) for read in profiles.values()), "profiles": profiles}
    with open(options.out, "w", encoding="utf-8") as handle:
        json.dump(summary, handle, indent=1)
        handle.write("\n")
    print(f"GENERATOR-CLOSURE: {'OK' if summary['closed'] else 'OPEN'} grammar={stem} profiles={len(profiles)} samples={options.count * len(profiles)} "
          f"targets={summary['final_targets']} refused={summary['refused_samples']} certified={summary['certified']}/{summary['certificates']}")
    return 0


def self_test():
    """Each open point alone, on readings made by hand, and the two texts that must refuse."""
    def reading(**change):
        generation = {"samples": 5, "accepted": 5, "refused": 0, "not_generated": 0, "targets": 0, "rules": 3, "rules_covered": 3, "rules_unreachable": 0, "branches": 2, "branches_unreachable": []}
        certificate = {"rules": 3, "proof": 0, "witness": 3, "unknown": 0, "fully_certified": True, "sample_parse_failures": 0}
        for key, value in change.items():
            (certificate if key in certificate and key != "rules" else generation)[key] = value
        return {"generation": generation, "certificates": {"0": certificate}}
    arms = [
        ("a whole reading is closed", judge({"p": reading()}) == []),
        ("a sample the parser refuses", len(judge({"p": reading(accepted=4, refused=1)})) == 1),
        ("no sample at all", len(judge({"p": reading(samples=0, accepted=0)})) == 1),
        ("a sample that could not be generated", len(judge({"p": reading(not_generated=1)})) == 1),
        ("a target left", len(judge({"p": reading(targets=1)})) == 1),
        ("a rule not covered", len(judge({"p": reading(rules_covered=2)})) == 1),
        ("a rule proven unreachable is none", judge({"p": reading(rules_covered=2, rules_unreachable=1)}) == []),
        ("a rule without a certificate", len(judge({"p": reading(unknown=1, fully_certified=False)})) == 1),
        ("a certificate with a failed parse", len(judge({"p": reading(sample_parse_failures=1)})) == 1),
        ("a branch that another profile opens", judge({"p": reading(branches_unreachable=["b1"]), "q": reading(branches_unreachable=["b2"])}) == []),
        ("a branch that no profile opens", len(judge({"p": reading(branches_unreachable=["b1"]), "q": reading(branches_unreachable=["b1"])})) == 1),
        ("the certificate line is read", read_certificate("CERTIFICATE-COVERAGE: grammar='g' entry='g' samples=1 total=15 proof=0 witness=15 UNKNOWN=0 fully_certified=true (sample_parse_failures=0, proof_reverify_failures=0)\n")["witness"] == 15),
    ]
    for label, call in (("no certificate line", lambda: read_certificate("nothing")), ("a report that is not there", lambda: load("/nonexistent/report.json"))):
        try:
            call()
            arms.append((label, False))
        except Refusal:
            arms.append((label, True))
    failed = [label for label, held in arms if not held]
    for label in failed:
        print(f"self-test: FAILED: {label}")
    print(f"GENERATOR-CLOSURE-SELF-TEST: {'PASSED' if not failed else 'FAILED'} arms={len(arms)} failed={len(failed)}")
    return 0 if not failed else 1


def main():
    if sys.argv[1:] == ["--self-test"]:
        return self_test()
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    for name in ("--pipeline", "--grammar", "--work", "--out"):
        parser.add_argument(name, required=True)
    parser.add_argument("--profile", action="append")
    parser.add_argument("--count", type=int, default=500)
    parser.add_argument("--threshold", type=int, default=10)
    parser.add_argument("--seed", type=int, action="append")
    options = parser.parse_args()
    options.seed = options.seed or [0, 7, 42]
    os.makedirs(options.work, exist_ok=True)
    try:
        return measure(options)
    except Refusal as refusal:
        sys.stderr.write(f"GENERATOR-CLOSURE: REFUSED {refusal}\n")
        return 2


if __name__ == "__main__":
    sys.exit(main())
