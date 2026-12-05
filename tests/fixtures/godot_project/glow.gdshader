shader_type canvas_item;

uniform vec4 glow_color : source_color = vec4(1.0, 0.8, 0.2, 1.0);
uniform float strength = 0.5;

void fragment() {
	vec4 tex = texture(TEXTURE, UV);
	COLOR = mix(tex, glow_color, strength * tex.a);
}
