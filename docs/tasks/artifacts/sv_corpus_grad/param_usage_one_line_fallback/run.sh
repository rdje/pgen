#!/usr/bin/env bash
# run.sh — the readings of SV-CORPUS-GRAD.13c.2v.45 and .13c.2v.46. No build: the probes on disk, the grammar interpreter,
# and, where the host has them, two reference tools.
#
# The grammar read here is the one svpp release 1.0.18 shipped (commit 5a17149d5), taken from git, so the script reads the
# same grammar after a later release moves the file. The probe is whichever is on disk; its digest is printed first.
#
#   bash docs/tasks/artifacts/sv_corpus_grad/param_usage_one_line_fallback/run.sh > …/readings.txt
#
# EXIT 0 every section ran; 2 a tool or a file it needs is missing.
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../../../.." && pwd)"
cd "$ROOT" || exit 2
A=docs/tasks/artifacts/sv_corpus_grad/param_usage_one_line_fallback
W=rust/target/param_usage_one_line_fallback
P=rust/target/release/parseability_probe
AP=rust/target/debug/ast_pipeline
RELEASED_REV=5a17149d5
PROFILES="sv_2017 verilog_2005 sv_2023 sv_2023_tolerant"
mkdir -p "$W"
[ -x "$P" ] && [ -x "$AP" ] || { echo "PARAM-USAGE-FALLBACK-REFUSED: $P or $AP is missing" >&2; exit 2; }
git show "$RELEASED_REV:grammars/systemverilog_preprocessor.ebnf" > "$W/released.ebnf" || exit 2

# Two copies of the released grammar: one without the second alternative, one with it live under 1800-2023 only.
python3 -I - "$W" <<'EOF' || exit 2
import pathlib, sys
w = pathlib.Path(sys.argv[1])
s = (w / "released.ebnf").read_text(encoding="utf-8")
old = "@branch_policy: ordered\np_macro_usage_arguments := macro_usage_arguments_lines\n                         | macro_usage_arguments\n"
assert s.count(old) == 1, "the released rule is not where this script expects it"
(w / "without_second.ebnf").write_text(s.replace(old, "p_macro_usage_arguments := macro_usage_arguments_lines\n"), encoding="utf-8")
(w / "candidate.ebnf").write_text(s.replace(old, (
    "p_macro_usage_arguments := macro_usage_arguments_lines\n"
    "                         | macro_usage_arguments_line\n"
    "@profiles: [\"sv_2023\", \"sv_2023_tolerant\"]\n"
    "macro_usage_arguments_line := macro_usage_arguments\n"
    "                           -> $text\n")), encoding="utf-8")
EOF

arguments_of() { grep -o '"arguments": \("[^"]*"\|\[\]\)' "$1" 2>/dev/null | sed -E 's/"arguments": //' | tr '\n' ' ' | sed -E 's/ $//'; }

echo "PARAM-USAGE-FALLBACK: probe=$P sha256=$(shasum -a 256 "$P" | cut -c1-12) grammar=$RELEASED_REV:grammars/systemverilog_preprocessor.ebnf sha256=$(shasum -a 256 "$W/released.ebnf" | cut -c1-12)"
echo
echo "# 1. The svpp tree on the probe: the arguments of each parameter usage, per profile"
for t in param_bracket_unclosed param_bracket_closed_later param_two_lines param_one_line; do
  for prof in $PROFILES; do
    rm -f "$W/tree.json"
    "$P" --parse-dump-ast-pretty systemverilog_preprocessor "$A/texts/$t.sv" "$W/tree.json" --profile "$prof" > "$W/tree.out" 2>&1; rc=$?
    echo "TREE: text=$t profile=$prof rc=$rc arguments=$(arguments_of "$W/tree.json")"
  done
done
echo
echo "# 2. The interpreter: the released grammar, the copy without the second alternative, the candidate"
for prof in $PROFILES; do
  for t in param_bracket_unclosed param_bracket_closed_later param_two_lines param_one_line corpus_two_usages; do
    line="INTERPRETED: profile=$prof text=$t"
    for g in released without_second candidate; do
      rm -f "$W/i_$g.json"
      "$AP" "$W/$g.ebnf" --grammar-profile "$prof" --interpret-parse "$A/texts/$t.sv" --interpret-parse-ast-json "$W/i_$g.json" > "$W/i_$g.out" 2>&1
      line="$line $g=$(arguments_of "$W/i_$g.json")"
    done
    if cmp -s "$W/i_released.json" "$W/i_candidate.json"; then line="$line candidate_tree=same"; else line="$line candidate_tree=MOVED"; fi
    echo "$line"
  done
done
echo
echo "# 3. The pipeline (the preprocessing service, then the SystemVerilog parse), both readers"
for t in pipe_param_unclosed pipe_param_closed_later pipe_param_opener_alone pipe_text_opener_alone pipe_default_opener_alone; do
  for prof in sv_2017 sv_2023; do
    for reader in tree stage; do
      "$P" --parse systemverilog "$A/texts/$t.sv" --preprocess --profile "$prof" --expander "$reader" > "$W/pipe.out" 2>&1; rc=$?
      if grep -q 'parse_full passed' "$W/pipe.out"; then verdict="passed"
      else verdict="refused: $(grep -E 'preprocess_failed|rejected|failed' "$W/pipe.out" | head -1 | sed -E "s#^preprocess_failed[^:]*: ?##; s#$ROOT/##g; s#$A/texts/##g; s# — IEEE.*##" | cut -c1-110)"; fi
      echo "PIPELINE: text=$t profile=$prof reader=$reader rc=$rc $verdict"
    done
  done
done
echo
echo "# 4. Two reference tools, where the host has them (each reads the text with its own default edition)"
for t in pipe_param_unclosed pipe_param_closed_later pipe_param_opener_alone pipe_text_opener_alone pipe_default_opener_alone; do
  cp "$A/texts/$t.sv" "$W/ref.v"
  if command -v verilator > /dev/null; then
    (cd "$W" && verilator -E ref.v > ref_v.out 2> ref_v.err); rc=$?
    echo "REFERENCE: tool=verilator text=$t rc=$rc $(grep -E '%Error' "$W/ref_v.err" | head -1 | sed -E 's/^%Error: ref.v:[0-9:]+ //' | cut -c1-70) expanded=$(grep -v -E '^$|^`line' "$W/ref_v.out" | tr '\n' '|' | cut -c1-60)"
  else echo "REFERENCE: tool=verilator not on this host"; fi
  if command -v iverilog > /dev/null; then
    (cd "$W" && iverilog -g2012 -E -o ref_i.out ref.v 2> ref_i.err); rc=$?
    echo "REFERENCE: tool=iverilog text=$t rc=$rc expanded=$(grep -v '^$' "$W/ref_i.out" 2>/dev/null | tr '\n' '|' | cut -c1-60)"
  else echo "REFERENCE: tool=iverilog not on this host"; fi
done
command -v verilator > /dev/null && echo "REFERENCE: $(verilator --version | head -1)"
command -v iverilog > /dev/null && echo "REFERENCE: $(iverilog -V 2>/dev/null | head -1)"
echo
echo "# 5. The corpus, read as text: the two lanes' files, as the lanes' own tables list them"
python3 -I - <<'EOF' || exit 2
import pathlib, re
lanes = {"sv": "stimuli/sv/characterization/results.tsv", "verilog_2005": "stimuli/sv/characterization/results_v2005.tsv"}
layout = rb"(?:[ \t]|\r?\n|//[^\r\n]*\r?\n|/\*.*?\*/)*"
# a directive whose parameter IS a macro usage with a list; the layout between its tokens may cross lines
param = re.compile(rb"`(timescale|default_nettype|unconnected_drive|begin_keywords|undef|ifdef|ifndef|elsif)\b" + layout + rb"`(?!\s)(?:[A-Za-z_][A-Za-z0-9_$]*|\\[^ \t\r\n]+)" + layout + rb"\(([^\r\n]*)", re.S)
second = re.compile(rb"`timescale\b[^\r\n`/]*/" + layout + rb"`(?!\s)[A-Za-z_][A-Za-z0-9_$]*" + layout + rb"\(([^\r\n]*)", re.S)
inc = re.compile(rb"`(?:include|line)\b[ \t]*`(?!\s)[A-Za-z_][A-Za-z0-9_$]*[ \t]*\(([^\r\n]*)")
define = re.compile(rb"`define[ \t]+(?:[A-Za-z_][A-Za-z0-9_$]*|\\[^ \t\r\n]+)\(")
strings = re.compile(rb'"(?:[^"\\\r\n]|\\.)*"')
def unequal(b):
    b = strings.sub(b'""', b)
    return b.count(b"[") != b.count(b"]") or b.count(b"{") != b.count(b"}")
def formal_list(data, open_at):
    depth, i, in_str = 0, open_at, False
    while i < len(data):
        c = data[i:i + 1]
        if in_str:
            if c == b"\\":
                i += 2
                continue
            if c == b'"':
                in_str = False
        elif c == b'"':
            in_str = True
        elif c == b"(":
            depth += 1
        elif c == b")":
            depth -= 1
            if depth == 0:
                return data[open_at + 1:i]
        elif c == b"\n" and data[i - 1:i] != b"\\" and data[i - 2:i] != b"\\\r":
            return None
        i += 1
    return None
def parenthesis_inside_a_pair(b):
    """a `(` met while a bracket or a brace is the innermost open pair"""
    stack = []
    for c in strings.sub(b'""', b).decode("latin-1"):
        if c in "([{":
            if c == "(" and stack and stack[-1] in "[{":
                return True
            stack.append(c)
        elif c in ")]}" and stack and "([{".index(stack[-1]) == ")]}".index(c):
            stack.pop()
    return False
for lane, table in lanes.items():
    listed = [line.rstrip("\n").split("\t")[2] for line in open(table, encoding="utf-8") if line.count("\t") >= 2]
    files = [f for f in listed if pathlib.Path(f).is_file()]
    if not files:
        raise SystemExit(f"PARAM-USAGE-FALLBACK-REFUSED: {table} lists {len(listed)} files and none is on disk")
    p_n = p_u = i_n = i_u = d_n = d_u = d_p = 0
    for f in files:
        data = pathlib.Path(f).read_bytes()
        for m in list(param.finditer(data)) + list(second.finditer(data)):
            p_n += 1
            p_u += unequal(m.group(m.lastindex))
        for m in inc.finditer(data):
            i_n += 1
            i_u += unequal(m.group(1))
        for m in define.finditer(data):
            fl = formal_list(data, m.end() - 1)
            if fl is not None and b"=" in fl:
                d_n += 1
                d_u += unequal(fl)
                d_p += parenthesis_inside_a_pair(fl)
    print(f"CORPUS: lane={lane} listed={len(listed)} files={len(files)} parameter_usages_with_a_list={p_n} unequal_brackets_or_braces={p_u} "
          f"include_or_line_usages_with_a_list={i_n} unequal={i_u} defines_with_a_default={d_n} unequal={d_u} "
          f"with_a_parenthesis_inside_brackets_or_braces={d_p}")
EOF
echo
echo "# 6. Fourteen shapes of a list, read three ways: the parser's tree (the list as a directive's parameter), the service's"
echo "#    scanner (the list in text, sv_2017, the default reader), and Verilator. \`closed:\` shows what the list holds."
python3 -I - "$P" "$W" <<'PYEOF' || exit 2
import json, pathlib, re, shutil, subprocess, sys
probe, w = sys.argv[1], pathlib.Path(sys.argv[2])
shapes = ["[)", "{)", "])", "})", "[)])", "[}])", "x[1,(])", "[(])", "{(})", "[{])", "{[}])", "(])", "({)})", "[(]))"]
verilator = shutil.which("verilator")
def tree(shape, profile):
    f = w / "shape_tree.sv"; f.write_text("`timescale `M(" + shape + "\nend\n")
    out = w / "shape_tree.json"; out.unlink(missing_ok=True)
    subprocess.run([probe, "--parse-dump-ast-pretty", "systemverilog_preprocessor", str(f), str(out), "--profile", profile], capture_output=True)
    try:
        args = json.loads(out.read_text())["content"]["Json"]["items"][0]["body"]["macro"]["arguments"]
    except Exception:
        return "no-tree"
    return "none" if args == [] else "closed:" + args.replace("\n", "\\n")
def service(shape):
    f = w / "shape_pipe.sv"; f.write_text("`define M(a=,b=,c=,d=) <a|b|c|d>\nmodule m; wire q `M(" + shape + " ; endmodule\n")
    out = w / "shape_pipe.pp"; out.unlink(missing_ok=True)
    done = subprocess.run([probe, "--parse", "systemverilog", str(f), "--preprocess", "--profile", "sv_2017", "--emit-preprocessed", str(out)], capture_output=True, text=True)
    text = done.stdout + done.stderr
    m = re.search(r"never closes: (the `.` opened|the input ends|the string literal|the escaped identifier)", text)
    if m:
        return "unclosed(" + m.group(1).replace("the ", "").replace(" opened", " open").replace("input ends", "end of input") + ")"
    if "without a complete argument list" in text:
        return "unclosed"
    if out.is_file():
        m = re.search(r"wire q <(.*)\|\|\|> ; endmodule", out.read_text())
        if m:
            return "closed:(" + m.group(1) + ")"
    return "other"
def reference(shape):
    if not verilator:
        return "not-on-this-host"
    f = w / "shape_ref.v"; f.write_text("`define M(a=,b=,c=,d=) <a|b|c|d>\nmodule m; wire q `M(" + shape + " ; endmodule\n")
    done = subprocess.run([verilator, "-E", f.name], capture_output=True, text=True, cwd=w)
    if "EOF in define argument list" in done.stderr:
        return "unclosed"
    m = re.search(r"wire q <(.*)\|\|\|> ; endmodule", done.stdout)
    return "closed:(" + m.group(1) + ")" if m else "other"
agree_service = agree_reference = 0
for shape in shapes:
    t23, t17, s, r = tree(shape, "sv_2023"), tree(shape, "sv_2017"), service(shape), reference(shape)
    same = lambda a, b: (a.startswith("closed:") and a == b) or (not a.startswith("closed:") and not b.startswith("closed:"))
    agree_service += same(t23, s)
    agree_reference += same(s, r)
    print(f"SHAPE: list=M({shape} tree_sv_2023={t23} tree_sv_2017={t17} service={s} verilator={r}")
print(f"SHAPES: {len(shapes)} read; the sv_2023 tree and the service agree on {agree_service}; the service and Verilator agree on {agree_reference}")
PYEOF
