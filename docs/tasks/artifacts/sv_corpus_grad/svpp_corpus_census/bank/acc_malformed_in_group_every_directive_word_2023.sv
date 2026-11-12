`ifdef PGEN_BANK_NOT_DEFINED
`define
`undef
`include foo.sv
`timescale 1ns
`default_nettype bogus
`unconnected_drive bogus
`pragma
`line bogus
`begin_keywords bogus
`timescale `undefineall `celldefine `endcelldefine `resetall `nounconnected_drive `end_keywords
`endif
