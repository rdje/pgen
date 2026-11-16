`define M(x) x
module m; int a = `M(1 /* c
 */ + 2);
`define N 5
int c = `N;
endmodule
