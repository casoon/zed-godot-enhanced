; Outline entries for Godot scene (.tscn), resource (.tres), and project (.godot) files.
(section
    (identifier) @context
    (attribute
        (identifier) @_attr
        (string) @name)
    (#any-of? @_attr "name" "id" "signal" "type")) @item

(section
    (identifier) @name
    (#not-any-of? @name "node" "ext_resource" "sub_resource" "connection")) @item
