## Minimal fixture script for validating syntax highlighting, outline, LSP, and debugging in Zed.
class_name FixtureMain
extends Node2D

signal game_started(level_name: String)

enum State { IDLE, RUNNING, PAUSED }

const DEFAULT_SPEED: float = 200.0

@export var move_speed: float = DEFAULT_SPEED
var current_state: State = State.IDLE


#region Lifecycle
func _ready() -> void:
	current_state = State.IDLE
	print("FixtureMain ready at speed: ", move_speed)


func _physics_process(delta: float) -> void:
	if current_state != State.RUNNING:
		return
	var direction := Input.get_vector("ui_left", "ui_right", "ui_up", "ui_down")
	position += direction * move_speed * delta
#endregion


func _on_start_pressed() -> void:
	current_state = State.RUNNING
	game_started.emit("main")
