; Outline entries for Godot scene (.tscn), resource (.tres), and project (.godot) files.
; Each section type matches a single primary attribute to avoid duplicate outline items.

(section
    (identifier) @context
    (attribute
        (identifier) @_attr
        (string) @name)
    (#eq? @context "node")
    (#eq? @_attr "name")) @item

(section
    (identifier) @context
    (attribute
        (identifier) @_attr
        (string) @name)
    (#any-of? @context "ext_resource" "sub_resource")
    (#eq? @_attr "id")) @item

(section
    (identifier) @context
    (attribute
        (identifier) @_attr
        (string) @name)
    (#eq? @context "connection")
    (#eq? @_attr "signal")) @item

(section
    (identifier) @name
    (#not-any-of? @name "node" "ext_resource" "sub_resource" "connection")) @item
