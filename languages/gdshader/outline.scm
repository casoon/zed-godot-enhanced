(source_file
    (function_declaration
        name: (_) @name) @item
)

(source_file
    (uniform_declaration
        "uniform" @context
        specifier: (var_specifier
            name: (_) @name)) @item
)

(source_file
    (const_declaration
        "const" @context
        specifier: (var_specifier
            name: (_) @name)) @item
)

(source_file
    (struct_declaration
        "struct" @context
        name: (_) @name) @item
)
