`define P(a) $display(a , ``"b"); // c
module m; int x; initial begin `P(x) end endmodule
