; Run indicator on a script's `extends` line: runs the Godot project (main scene).
(
    (source
        (extends_statement) @run)
    (#set! tag godot-project)
)

; `class_name Foo extends Bar` on one line
(
    (source
        (class_name_statement
            extends: (_) @run))
    (#set! tag godot-project)
)
