class c;
  rand int len;
  rand bit mode;
  constraint k { mode == 1 -> len < 10; }
endclass
