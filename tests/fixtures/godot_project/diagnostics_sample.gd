## Deliberately broken script: the Godot language server must report errors here.
extends Node

var player: Player


func _ready() -> void:
	player.take_damage("ten")
	undefined_function()
	var x: int = "text"
