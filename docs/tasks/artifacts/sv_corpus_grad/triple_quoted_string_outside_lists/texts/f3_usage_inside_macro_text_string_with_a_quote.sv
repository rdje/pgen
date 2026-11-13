`define M 1
`define N """a "`M" b"""
module m; initial $display(`N); endmodule
