// SVPP-EXPANSION.9.3(d) - an INVALID pin (preprocess=1), the 1800-2023 reading of the SAME text: a directive is all on one line; must keep REJECTING under sv_2023.
// the byte twin of control_macro_formal_list_newline.sv (sv_2017) and tolerated_macro_formal_list_newline.sv (sv_2023_tolerant)
// IEEE 1800-2023 22.2 "Unless specified below as supporting multiple lines, compiler directives shall be all on one line" (docs/systemverilog/2023/txt/section-22-compiler-directives.txt:75); 22.5.1 specifies more than one line for the macro TEXT alone, by a backslash before the newline (docs/systemverilog/2023/txt/section-22-compiler-directives.txt:148-149); IEEE 1800-2017 22.2 has no such sentence (0 hits for "all on one line" in docs/systemverilog/2017/txt/section-22-compiler-directives.txt)
`define ARGPAR(a,
  b) (a+b)
module m;
  initial $display(`ARGPAR(1,2));
endmodule
