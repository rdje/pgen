`define M(x) x
module m; int a = `M(1 /* c
 */ + 2);
int c = 4;
endmodule
