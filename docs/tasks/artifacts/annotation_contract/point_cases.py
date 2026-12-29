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
    ("p4c_self_recursive_spread", 'l := num "," l -> [$1, $3*] | num\n' + NUM, "l", ["1", "1,2", "1,2,3"]),
    ("p4d_extract_items", 'l := num ("," num)* -> [$1, $2::2*]\n' + NUM, "l", ["1", "1,2,3"]),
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
    ("p8d_explicit_ws_star", 'r := "a" /\\s*/ "b"\n', "r", ["a b", "ab", "a  b"]),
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
    # the books' store examples (points 11 and 12), each a complete grammar: what the book shows, measured
    ("p11y_book_store_shape",
     '@fact_kind: { name: type_name, attributes: [origin] }\n'
     'prog := item+\n'
     'item := type_declaration | variable_declaration\n'
     '@emit_fact: { kind: type_name, name: $3, origin: typedef }\n'
     'type_declaration := "typedef" data_type identifier ";"\n'
     'variable_declaration := known_type_identifier identifier ";"\n'
     '@predicate: { name: has_fact, args: [type_name, $1], phase: post }\n'
     'known_type_identifier := identifier\n'
     'data_type := "int" | "logic"\n'
     'identifier := /[a-z_][a-z0-9_]*/\n',
     "prog", ["typedef int my_t; my_t x;", "my_t x;", "typedef int my_t; your_t x;"]),
    ("p11z_book_store_templates",
     '@fact_kind: { name: type_name, attributes: [origin] }\n'
     'prog := item+\n'
     'item := type_declaration | use\n'
     '@emit_fact: { kind: type_name, name: $name, origin: typedef }\n'
     'type_declaration := "typedef" data_type identifier ";" -> {kind: "typedef", name: $3}\n'
     'use := known_type identifier ";" -> {type: $1, name: $2}\n'
     '@predicate: { name: has_fact, args: [type_name, $1], phase: post }\n'
     'known_type := identifier -> {kind: "type_ref", name: $1}\n'
     'data_type := "int" | "logic"\n'
     'identifier := /[a-z_][a-z0-9_]*/\n',
     "prog", ["typedef int my_t; my_t x;", "my_t x;", "typedef int my_t; your_t x;"]),
    # ENGINE-UNIVERSAL-SERVICES.201: a positional @emit_fact reference on a rule with an object template
    ("p11x_emit_positional_on_template",
     '@fact_kind: { name: type_name, attributes: [origin] }\n'
     'prog := item+\n'
     'item := type_declaration | use\n'
     '@emit_fact: { kind: type_name, name: $3, origin: typedef }\n'
     'type_declaration := "typedef" data_type identifier ";" -> {kind: "typedef", name: $3}\n'
     'use := known_type identifier ";" -> {type: $1, name: $2}\n'
     '@predicate: { name: has_fact, args: [type_name, $1], phase: post }\n'
     'known_type := identifier -> {kind: "type_ref", name: $1}\n'
     'data_type := "int" | "logic"\n'
     'identifier := /[a-z_][a-z0-9_]*/\n',
     "prog", ["typedef int my_t; my_t x;", "my_t x;", "typedef int my_t; your_t x;"]),
    # point 3: a group that is a whole alternative (not the whole body) broadcasts its annotation
    ("p3c_whole_alternative_group", 'r := "z" | ("a" | "b") -> "x"\n', "r", ["z", "a", "b"]),
    # ENGINE-UNIVERSAL-SERVICES.189: an inline group's alternative takes no template of its rule, only the default
    ("p189a_op_chain_inline_operator", 'e := num (("+" | "-") num)* -> {first: $1, rest: $2}\nnum := /[0-9]+/\n', "e", ["1+2-3", "1"]),
    ("p189b_group_mid_sequence", 'r := "a" ("x" | "y") "b" -> {k: $2, t: $3}\n', "r", ["axb", "ayb"]),
    ("p189c_group_in_second_alternative", 'r := "z" -> "zz" | "a" ("x" | "y") -> {k: $2}\n', "r", ["z", "ax", "ay"]),
    ("p189d_group_under_quantifier", 'l := "[" ("a" | "b")+ "]" -> {items: $2}\n', "l", ["[ab]", "[ba]"]),
    ("p189e_named_rule_template", 'r := "a" pick -> {x: $2}\npick := "b" -> "B" | "c" -> "C"\n', "r", ["ab", "ac"]),
    # point 11: the scope directives take kind; name is refused at load
    ("p11s_open_scope_kind", '@open_scope: { kind: module }\nr := "module" /[a-z]+/ ";"\n', "r", ["module m;"]),
    ("p11t_open_scope_name", '@open_scope: { name: module }\nr := "module" /[a-z]+/ ";"\n', "r", ["module m;"]),
    # point 11: $head is a named reference; it resolves to the template's head key, and only then
    ("p11u_head_named_key", 'prog := decl use\n@emit_fact: { kind: k, name: $2 }\ndecl := "t" ident ";"\n@predicate: { name: has_fact, args: [k, $head], phase: post }\nuse := ident -> {head: $1}\nident := /[a-z]+/\n', "prog", ["t foo;foo", "t foo;bar"]),
    ("p11v_head_no_key", 'prog := decl use\n@emit_fact: { kind: k, name: $2 }\ndecl := "t" ident ";"\n@predicate: { name: has_fact, args: [k, $head], phase: post }\nuse := ident\nident := /[a-z]+/\n', "prog", ["t foo;foo", "t foo;bar"]),
    # .15: an extraction index past usize (the shipped grammar read it as 1, the separators)
    ("p15e_extraction_index_past_usize", 'l := num ("," num)* -> [$1, $2::99999999999999999999*]\nnum := /[0-9]+/\n', "l", ["1,2,3"]),
    # .15: what an optional that did not match gives (the template grammar's `spread_suffix?`; read as [] by the interpreter)
    ("p15s_absent_optional_suffix", 'e := "x" "::" t s? -> {target: $3, spread: $4}\nt := "last" | /[1-9][0-9]*/\ns := "*" -> "true"\n', "e", ["x::last", "x::last*", "x::2"]),
    # .15 slice 2: a reference past its alternative, and an extraction past its group, refuse the grammar at load;
    # the same templates within bounds load and give the alias, or [] without it
    ("p15b_ref_past_sequence", 'imp := "import" q ("as" id)? -> {path: $2, alias: $4}\nq := /"[^"]*"/\nid := /[a-z]+/\n', "imp", ['import "g" as ns']),
    ("p15b_ref_past_one_part", 'r := "a" -> $2\n', "r", ["a"]),
    ("p15b_extraction_past_group", 'l := num ("," num)* -> [$1, $2::3*]\nnum := /[0-9]+/\n', "l", ["1,2,3"]),
    ("p15b_alias_within_bounds", 'imp := "import" q ("as" id)? -> {path: $2, alias: $3::2*}\nq := /"[^"]*"/\nid := /[a-z]+/\n', "imp", ['import "g" as ns', 'import "g"']),
]
