// SV-AST-SHAPE-FIDELITY.19 (release 1.0.257) - an ANSI TASK/FUNCTION PORT ITEM named after a $unit typedef (iverilog
// sv_type_identifier_task_function_argument_name.v:16, :24, :48, :56). A.2.7 tf_port_item ::= { attribute_instance }
// [ tf_port_direction ] [ var ] data_type_or_implicit [ port_identifier { variable_dimension } [ = expression ] ], and
// footnote 23: outside a prototype the item names its port. So `input T` is direction + implicit type + the port T,
// and the bare `T` after `input T value` is the next port, named T. The candidate refused this at the first `)`.
typedef int T;
module m;
  function int f(input T);
    return 1;
  endfunction
  function int g(input T value, T);
    return 1;
  endfunction
  task t(input T, output int r);
    r = 1;
  endtask
endmodule
