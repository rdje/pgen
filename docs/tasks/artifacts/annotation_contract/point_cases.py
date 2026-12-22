"""ANNOTATION-CONTRACT `.2` to `.13`: one minimal grammar per question of GRAMORPH's points 1 to 12.

Each case is (name, grammar, entry rule, inputs). The name's prefix `pN` is the point. The interpreter half was read
case by case on 2026-12-22; `both_backends.py` reads every case on both backends. Data only: no I/O here.
"""

NUM = 'num := /[0-9]+/\n'
CASES = [
    # point 1: the default return
    ("p1a_single_no_ann", 'r := "a"\n', "r", ["a"]),
    ("p1b_seq_no_ann", 'r := "a" "b"\n', "r", ["ab"]),
    ("p1c_seq3_no_ann", 'r := "a" "b" "c"\n', "r", ["abc"]),
    ("p1d_bare_arrow", 'r := "a" "b" ->\n', "r", ["ab"]),
    ("p1e_choice_no_ann", 'r := "a" | "b"\n', "r", ["a", "b"]),
    ("p1f_choice_seq_no_ann", 'r := "a" "b" | "c"\n', "r", ["ab", "c"]),
    ("p1g_nonterm_seq_no_ann", 'r := num "+" num\n' + NUM, "r", ["1+2"]),
    # point 2: the reach of a trailing ->
    ("p2a_trailing_on_choice", 'r := "a" | "b" | "c" -> "x"\n', "r", ["a", "b", "c"]),
    ("p2b_ref593_keyword", "r := 'class' | 'function' -> \"keyword\"\n", "r", ["class", "function"]),
    ("p2c_group_broadcast", 'r := ("a" | "b" | "c") -> "x"\n', "r", ["a", "b", "c"]),
    ("p2d_ref593_grouped", "r := ('class' | 'function') -> \"keyword\"\n", "r", ["class", "function"]),
    # point 3: a sequence ending in a group
    ("p3a_seq_then_group", 'x := "a" ("b" | "c") -> {f: $1, g: $2}\n', "x", ["ab", "ac"]),
    ("p3b_seq_then_group_d1", 'x := "a" ("b" | "c") -> $1\n', "x", ["ab", "ac"]),
    # point 4: * on a repetition
    ("p4a_spread_items", 'l := num ("," num)* -> [$1, $2*]\n' + NUM, "l", ["1", "1,2", "1,2,3"]),
    ("p4b_no_spread", 'l := num ("," num)* -> [$1, $2]\n' + NUM, "l", ["1,2,3"]),
    # point 5: extraction indices
    ("p5a_extract_1", 'l := num ("," num)* -> [$1, $2::1*]\n' + NUM, "l", ["1,2,3"]),
    ("p5b_extract_2", 'l := num ("," num)* -> [$1, $2::2*]\n' + NUM, "l", ["1,2,3"]),
    ("p5c_extract_3_of_2", 'l := num ("," num)* -> [$1, $2::3*]\n' + NUM, "l", ["1,2,3"]),
    ("p5d_extract_2_nospread", 'l := num ("," num)* -> [$1, $2::2]\n' + NUM, "l", ["1,2,3"]),
    ("p5e_ref451_three_elems_4", "l := num (',' /\\s*/ num)* -> [$1, $2::4*]\n" + NUM, "l", ["1, 2, 3"]),
    ("p5f_ref451_three_elems_3", "l := num (',' /\\s*/ num)* -> [$1, $2::3*]\n" + NUM, "l", ["1, 2, 3"]),
    # point 6: a raw child (no ->) inside JSON
    ("p6a_raw_child_in_json", 'r := "a" pair -> {x: $2}\npair := "b" "c"\n', "r", ["abc"]),
    ("p6b_raw_terminal_in_json", 'r := "a" "b" -> {x: $2}\n', "r", ["ab"]),
    ("p6c_raw_choice_in_json", 'r := "a" pick -> {x: $2}\npick := "b" | "c"\n', "r", ["ab"]),
    # point 7: the default choice policy, in a rule, an inline group, a quantified choice
    ("p7a_rule_choice", 'r := "a" | "a" "b"\n', "r", ["a", "ab"]),
    ("p7b_inline_group", 'r := ("a" | "a" "b") "c"\n', "r", ["ac", "abc"]),
    ("p7c_quantified_choice", 'r := ("a" | "a" "b")+\n', "r", ["aab", "aba"]),
    # point 8: layout, $text and spans
    ("p8a_text_with_layout", 'r := "a" "b" -> $text\n', "r", ["ab", "a b", " a b"]),
    ("p8b_explicit_ws_plus", 'r := "a" /\\s+/ "b"\n', "r", ["a b", "ab"]),
    ("p8c_neg_lookahead_layout", 'r := "a" !"b" /[a-z]/\n', "r", ["ac", "a b", "a c"]),
    # point 9: left recursion without the flag
    ("p9a_direct_lr", 'e := e "+" num | num\n' + NUM, "e", ["1", "1+2", "1+2+3"]),
    # point 10: a bare identifier as a value
    ("p10a_bare_ident", 'r := "a" -> node_kind\n', "r", ["a"]),
    ("p10b_bare_ident_in_json", 'r := "a" -> {kind: node_kind}\n', "r", ["a"]),
    # points 11 and 12: which text the fact holds, $head, the @fact_kind key
    ("p11a_kind_key", '@fact_kind: {kind: tname, exportable: true}\n' + 'prog := decl use\n@emit_fact: tname\ndecl := "t" ident ";"\n@predicate: has_fact(tname, $head)\nuse := ident\nident := /[a-z]+/\n', "prog",
     ["t foo;foo", "t foo;bar", "t foo;t", "t foo;tfoo"]),
    ("p11b_name_key", '@fact_kind: {name: tname, exportable: true}\n' + 'prog := decl use\n@emit_fact: tname\ndecl := "t" ident ";"\n@predicate: has_fact(tname, $head)\nuse := ident\nident := /[a-z]+/\n', "prog",
     ["t foo;foo", "t foo;bar"]),
    ("p11c_no_fact_kind", 'prog := decl use\n@emit_fact: tname\ndecl := "t" ident ";"\n@predicate: has_fact(tname, $head)\nuse := ident\nident := /[a-z]+/\n', "prog", ["t foo;foo", "t foo;bar"]),
    ('p11d_head', '@fact_kind: { name: tname, attributes: [family] }\nprog := decl use\n@emit_fact: { kind: tname, name: $2, family: t }\ndecl := "t" ident ";"\n@predicate: has_fact(tname, $head)\nuse := ident\nident := /[a-z]+/\n', "prog", ['t foo;foo', 't foo;bar', 't foo;t', 't foo;tfoo']),
    ('p11e_dollar1', '@fact_kind: { name: tname, attributes: [family] }\nprog := decl use\n@emit_fact: { kind: tname, name: $2, family: t }\ndecl := "t" ident ";"\n@predicate: has_fact(tname, $1)\nuse := ident\nident := /[a-z]+/\n', "prog", ['t foo;foo', 't foo;bar', 't foo;t', 't foo;tfoo']),
    ('p11f_text', '@fact_kind: { name: tname, attributes: [family] }\nprog := decl use\n@emit_fact: { kind: tname, name: $2, family: t }\ndecl := "t" ident ";"\n@predicate: has_fact(tname, $text)\nuse := ident\nident := /[a-z]+/\n', "prog", ['t foo;foo', 't foo;bar', 't foo;t', 't foo;tfoo']),
    ('p11g_emit_text', '@fact_kind: { name: tname, attributes: [family] }\nprog := decl use\n@emit_fact: { kind: tname, name: $text, family: t }\ndecl := "t" ident ";"\n@predicate: has_fact(tname, $1)\nuse := ident\nident := /[a-z]+/\n', "prog", ['t foo;foo', 't foo;bar', 't foo;t', 't foo;tfoo']),
    ('p11h_obj_dollar1_post', '@fact_kind: { name: tname, attributes: [family] }\nprog := decl use\n@emit_fact: { kind: tname, name: $2, family: t }\ndecl := "t" ident ";"\n@predicate: { name: has_fact, args: [tname, $1], phase: post }\nuse := ident\nident := /[a-z]+/\n', "prog", ['t foo;foo', 't foo;bar', 't foo;t', 't foo;tfoo']),
    ('p11i_obj_head_post', '@fact_kind: { name: tname, attributes: [family] }\nprog := decl use\n@emit_fact: { kind: tname, name: $2, family: t }\ndecl := "t" ident ";"\n@predicate: { name: has_fact, args: [tname, $head], phase: post }\nuse := ident\nident := /[a-z]+/\n', "prog", ['t foo;foo', 't foo;bar', 't foo;t', 't foo;tfoo']),
    ('p11j_obj_text_post', '@fact_kind: { name: tname, attributes: [family] }\nprog := decl use\n@emit_fact: { kind: tname, name: $2, family: t }\ndecl := "t" ident ";"\n@predicate: { name: has_fact, args: [tname, $text], phase: post }\nuse := ident\nident := /[a-z]+/\n', "prog", ['t foo;foo', 't foo;bar', 't foo;t', 't foo;tfoo']),
    ('p11k_obj_dollar1_nophase', '@fact_kind: { name: tname, attributes: [family] }\nprog := decl use\n@emit_fact: { kind: tname, name: $2, family: t }\ndecl := "t" ident ";"\n@predicate: { name: has_fact, args: [tname, $1] }\nuse := ident\nident := /[a-z]+/\n', "prog", ['t foo;foo', 't foo;bar', 't foo;t', 't foo;tfoo']),
    ('p11l_obj_dollar1_pre', '@fact_kind: { name: tname, attributes: [family] }\nprog := decl use\n@emit_fact: { kind: tname, name: $2, family: t }\ndecl := "t" ident ";"\n@predicate: { name: has_fact, args: [tname, $1], phase: pre }\nuse := ident\nident := /[a-z]+/\n', "prog", ['t foo;foo', 't foo;bar', 't foo;t', 't foo;tfoo']),
    ('p11m_call_nocolon_dollar1', '@fact_kind: { name: tname, attributes: [family] }\nprog := decl use\n@emit_fact: { kind: tname, name: $2, family: t }\ndecl := "t" ident ";"\n@predicate has_fact(tname, $1)\nuse := ident\nident := /[a-z]+/\n', "prog", ['t foo;foo', 't foo;bar', 't foo;t', 't foo;tfoo']),
    ('p11n_call_nocolon_head', '@fact_kind: { name: tname, attributes: [family] }\nprog := decl use\n@emit_fact: { kind: tname, name: $2, family: t }\ndecl := "t" ident ";"\n@predicate has_fact(tname, $head)\nuse := ident\nident := /[a-z]+/\n', "prog", ['t foo;foo', 't foo;bar', 't foo;t', 't foo;tfoo']),
    ('p11o_emit_text', '@fact_kind: { name: tname, attributes: [family] }\nprog := decl use\n@emit_fact: { kind: tname, name: $text, family: t }\ndecl := "t" ident ";"\n@predicate: { name: has_fact, args: [tname, $1], phase: post }\nuse := ident\nident := /[a-z]+/\n', "prog", ['t foo;foo', 't foo;bar', 't foo;t', 't foo;tfoo']),
    ('p12a_kind_key_fk', '@fact_kind: {kind: tname, exportable: true}\nprog := decl use\n@emit_fact: { kind: tname, name: $2 }\ndecl := "t" ident ";"\n@predicate: { name: has_fact, args: [tname, $1], phase: post }\nuse := ident\nident := /[a-z]+/\n', "prog", ['t foo;foo', 't foo;bar']),
    ('p12b_name_key_attrs', '@fact_kind: { name: tname, attributes: [], exportable: true }\nprog := decl use\n@emit_fact: { kind: tname, name: $2 }\ndecl := "t" ident ";"\n@predicate: { name: has_fact, args: [tname, $1], phase: post }\nuse := ident\nident := /[a-z]+/\n', "prog", ['t foo;foo', 't foo;bar']),
    ('p12c_no_fact_kind', 'prog := decl use\n@emit_fact: { kind: tname, name: $2 }\ndecl := "t" ident ";"\n@predicate: { name: has_fact, args: [tname, $1], phase: post }\nuse := ident\nident := /[a-z]+/\n', "prog", ['t foo;foo', 't foo;bar']),
    ('p12d_undeclared_kind', '@fact_kind: { name: other, attributes: [] }\nprog := decl use\n@emit_fact: { kind: tname, name: $2 }\ndecl := "t" ident ";"\n@predicate: { name: has_fact, args: [tname, $1], phase: post }\nuse := ident\nident := /[a-z]+/\n', "prog", ['t foo;foo', 't foo;bar']),
    ('p12e_other_kind_declared', '@fact_kind: { name: other, attributes: [a] }\nprog := decl use\n@emit_fact: { kind: tname, name: $2 }\ndecl := "t" ident ";"\n@predicate: { name: has_fact, args: [tname, $1], phase: post }\nuse := ident\nident := /[a-z]+/\n', "prog", ["t foo;foo", "t foo;bar"]),
    ('p12f_same_kind_declared', '@fact_kind: { name: tname, attributes: [a] }\nprog := decl use\n@emit_fact: { kind: tname, name: $2 }\ndecl := "t" ident ";"\n@predicate: { name: has_fact, args: [tname, $1], phase: post }\nuse := ident\nident := /[a-z]+/\n', "prog", ["t foo;foo", "t foo;bar"]),
]
