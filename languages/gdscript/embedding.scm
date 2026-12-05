(
  (comment)* @context
  .
  (class_definition
    "class" @context
    name: (_) @name
    (class_body) @collapse) @item
)

(
  (comment)* @context
  .
  (function_definition
    "func" @context
    name: (_) @name
    (body) @collapse) @item
)

(
  (comment)* @context
  .
  (constructor_definition
    "func" @context
    "_init" @name
    (body) @collapse) @item
)

(
  (comment)* @context
  .
  (enum_definition
    "enum" @context
    name: (_) @name) @item
)

(
  (comment)* @context
  .
  (signal_statement
    "signal" @context
    (name) @name) @item
)
