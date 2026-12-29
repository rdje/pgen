// The declarations read by "Where Names Are Declared" (SystemVerilog parser book), one of each construct that
// declares a name, every name unique and spelled n_*. Read by where_names.py; see its docstring.
package n_pkg;
  parameter int n_pkg_param = 1;
  localparam int n_pkg_localparam = 2;
  typedef logic [7:0] n_typedef;
  typedef enum {n_enum_member_a, n_enum_member_b} n_enum_type;
  typedef struct packed { logic n_struct_member; } n_struct_type;
  int n_pkg_var;
  function automatic int n_function(input int n_func_arg);
    int n_func_local;
    return n_func_arg;
  endfunction
  task n_task(output int n_task_arg);
    n_task_arg = 0;
  endtask
endpackage

interface n_ifc (input logic n_ifc_port);
  logic n_ifc_sig;
  modport n_modport (input n_ifc_sig);
  clocking n_clocking @(posedge n_ifc_port);
    input n_ifc_sig;
  endclocking
endinterface

module n_mod #(parameter int n_mod_param = 3) (input logic n_ansi_port, output logic [1:0] n_ansi_out);
  import n_pkg::*;
  wire n_net;
  logic n_var;
  genvar n_genvar;
  n_ifc n_ifc_inst (.n_ifc_port(n_ansi_port));
  generate
    for (n_genvar = 0; n_genvar < 2; n_genvar++) begin : n_gen_block
      assign n_ansi_out[n_genvar] = n_net;
    end
  endgenerate
  always_comb begin : n_named_block
    int n_block_local;
    for (int n_for_var = 0; n_for_var < 2; n_for_var++) n_block_local = n_for_var;
  end
  let n_let(n_let_arg) = n_let_arg + 1;
  sequence n_sequence;
    n_var ##1 n_var;
  endsequence
  property n_property;
    @(posedge n_ansi_port) n_var |-> n_var;
  endproperty
  covergroup n_covergroup @(posedge n_ansi_port);
    n_coverpoint : coverpoint n_var;
  endgroup
  specify
    specparam n_specparam = 1;
  endspecify
endmodule

class n_base;
endclass

class n_class extends n_base;
  rand int n_class_prop;
  const int n_const_prop = 4;
  static int n_static_prop;
  int n_array[4];
  constraint n_constraint { n_class_prop < 10; }
  function new(int n_ctor_arg);
    super.new();
  endfunction
  virtual function void n_method();
    foreach (n_array[n_foreach_var]) n_array[n_foreach_var] = 0;
  endfunction
  extern function void n_extern_method();
endclass

program n_program;
endprogram

module n_mod2;
  logic n_clk;
  sequence n_seq_ports(n_seq_port); n_seq_port ##1 n_seq_port; endsequence
  sequence n_seq_locals; int n_seq_local; (1, n_seq_local = 0) ##1 n_clk; endsequence
  property n_prop_ports(n_prop_port); @(posedge n_clk) n_prop_port; endproperty
  covergroup n_cg_ports(int n_cg_port) @(posedge n_clk); endgroup
  initial fork : n_fork_block int n_fork_local; join
  if (1) begin : n_gen_suffix_named logic n_gen_local; end
  if (1) n_gen_prefix_named : begin logic n_gen_local2; end
endmodule

class n_class2;
  const local int n_const_local = 5;
  function new(); int n_ctor_local; endfunction
  function void n_method_ports(int n_method_port); endfunction
  extern function void n_extern_ports(int n_extern_port);
  task n_task2(); int n_task_local; endtask
endclass
