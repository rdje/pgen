module m;
  initial if (a ? b : c) x = 1;
  initial if (a ? b : c &&& d) x = 1;
  initial y = e matches 3 ? 1 : 0;
endmodule
