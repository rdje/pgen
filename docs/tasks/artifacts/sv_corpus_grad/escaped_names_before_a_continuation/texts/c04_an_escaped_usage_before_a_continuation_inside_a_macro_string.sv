`define \a 1
`define M(p) `"`\a\
 p`"
module m; string s = `M(q); endmodule
