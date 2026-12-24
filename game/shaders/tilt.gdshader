// Bascule-décentrement : flou progressif en haut et en bas de l'image, effet maquette.
shader_type canvas_item;
uniform sampler2D screen : hint_screen_texture, filter_linear, repeat_disable;
void fragment() {
	float d = SCREEN_UV.y - 0.55; float k = d < 0.0 ? smoothstep(0.26, 0.60, -d) : smoothstep(0.32, 0.62, d) * 0.6; vec3 c = vec3(0.0); vec2 r = SCREEN_PIXEL_SIZE * k * 5.0;
	if (k < 0.02) { c = textureLod(screen, SCREEN_UV, 0.0).rgb * 8.0; } else { for (int i = 0; i < 8; i++) { float a = float(i) * 2.399; c += textureLod(screen, SCREEN_UV + vec2(cos(a), sin(a)) * sqrt((float(i) + 0.5) / 8.0) * r, 0.0).rgb; } }
	vec2 v = SCREEN_UV - 0.5; COLOR = vec4(c / 8.0 * (1.0 - dot(v, v) * 0.45), 1.0);
}
