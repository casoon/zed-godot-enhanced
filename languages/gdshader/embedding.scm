(
  (comment)* @context
  .
  (function_declaration
    name: (_) @name
    (block) @collapse) @item
)

(
  (comment)* @context
  .
  (struct_declaration
    "struct" @context
    name: (_) @name) @item
)

(
  (comment)* @context
  .
  (uniform_declaration
    "uniform" @context
    specifier: (var_specifier
      name: (_) @name)) @item
)
