; Run indicator on the [gd_scene ...] header of a .tscn file: runs that scene.
(
    (resource
        (section
            (identifier) @run
            (#eq? @run "gd_scene")))
    (#set! tag godot-scene)
)
