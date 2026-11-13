`define H(x) """Hello, x"""
`define G(b) """a "b" c"""
`define Q(x) `"""v=x`"""
module m; initial begin $display(`H(world)); $display(`G(ZZ)); $display(`Q(7)); end endmodule
