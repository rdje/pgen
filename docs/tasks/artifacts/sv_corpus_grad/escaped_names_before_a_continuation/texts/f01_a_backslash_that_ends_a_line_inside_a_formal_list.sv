`define \a 1
`define \a\ 2
`define M(p = `\a\
) p
module m; wire [3:0] w = `M(); endmodule
