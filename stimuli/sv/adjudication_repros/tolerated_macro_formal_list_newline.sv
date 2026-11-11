// SVPP-EXPANSION.9.3(d) - a TOLERATED pin (preprocess=1), the family's sixth tolerated spelling: must keep ACCEPTING under sv_2023_tolerant, and under that profile alone among the 2023 ones.
// the byte twin of invalid_macro_formal_list_newline_sv2023.sv, which keeps sv_2023 refusing it
// admitted by a delegated call 2026-10-26, docs/decisions/project_sv_opt_in_tolerance_profile.md (addendum); the preprocessor grammar's rule tolerated_formal_newline
`define ARGPAR(a,
  b) (a+b)
module m;
  initial $display(`ARGPAR(1,2));
endmodule
