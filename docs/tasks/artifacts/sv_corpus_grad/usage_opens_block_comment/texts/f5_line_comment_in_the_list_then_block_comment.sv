`define M(x, y) x + y
module m; int a = `M(1, // c
 2) /* open
 `M(3, 4) still a comment */ ;
endmodule
