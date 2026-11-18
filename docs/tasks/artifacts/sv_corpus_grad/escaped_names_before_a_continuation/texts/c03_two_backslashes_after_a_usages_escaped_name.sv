`define \a\ 1
`define M `\a\\
 + 2
module m; wire [3:0] w = `M; endmodule
