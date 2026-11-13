`define MAC_WITH_3STR(foo) {foo, """foo foo foo""", foo}
module m; initial $display(`MAC_WITH_3STR("x")); endmodule
