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

; Run indicator on test functions (`func test_*`) for GUT / GdUnit4 workflows
(
    (source
        (function_definition
            name: (name) @run
            (#match? @run "^test_")))
    (#set! tag godot-test)
)
