`define MSG(x) `"a \
 x`" // a comment
module m; initial $display(`MSG(1)); endmodule
