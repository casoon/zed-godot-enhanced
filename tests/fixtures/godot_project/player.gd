class_name Player
extends CharacterBody2D

signal died

@export var health: int = 100


func take_damage(amount: int) -> void:
	health -= amount
	if health <= 0:
		died.emit()
