`define M(x) x
module m; int a = `M(1 /* c */
 + 2);
int c = `M(4);
endmodule
