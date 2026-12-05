(struct_declaration
  name: (_) @name) @definition.class

(function_declaration
  name: (ident) @name) @definition.function

(call_expr
  function: (ident) @name) @reference.call
