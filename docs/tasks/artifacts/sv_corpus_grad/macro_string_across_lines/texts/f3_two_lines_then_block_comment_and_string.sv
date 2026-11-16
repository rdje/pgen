`define MSG(x) `"a \
 x`" /* c */ + "b" // d
module m; string s = {`MSG(1)}; endmodule
