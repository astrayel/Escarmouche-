// Cadre de la façade choisie dans l'éditeur : liseré de largeur constante à l'écran, fond à peine voilé pour juger du matériau.
shader_type spatial;
render_mode unshaded, cull_disabled, depth_draw_never, blend_mix, shadows_disabled, fog_disabled;
void fragment() { vec2 e = min(UV, 1.0 - UV) / fwidth(UV); ALBEDO = vec3(1.0, 0.55, 0.08); ALPHA = min(e.x, e.y) < 3.0 ? 0.95 : 0.05; }
