module main;
`define TEST """
many
many
more
lines""" // end of macro
initial $display(`TEST);
endmodule
