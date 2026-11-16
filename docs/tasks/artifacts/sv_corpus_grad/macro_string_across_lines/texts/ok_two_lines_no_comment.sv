`define MSG(x) `"a \
 x`"
module m; initial $display(`MSG(1)); endmodule
