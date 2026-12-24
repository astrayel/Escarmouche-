// Tranche de terre du diorama : le bord haut suit le relief.
shader_type spatial;
render_mode cull_disabled;
#include "common.gdshaderinc"
varying vec3 wpos;
void vertex() { vec3 w = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz; float t = 1.0 - UV.y; float h = height_at(w.xz); w.y = mix(-4.5, h, t); VERTEX = (inverse(MODEL_MATRIX) * vec4(w, 1.0)).xyz; wpos = w; }
void fragment() { float u = wpos.x + wpos.z; vec4 n = texture(g_noise, vec2(u * 0.05, wpos.y * 0.19)), m = texture(g_noise, vec2(u * 0.31, wpos.y * 0.9)); float d = height_at(wpos.xz) - wpos.y + (n.r - 0.5) * 0.9; vec3 c = d < 0.25 ? vec3(0.10, 0.075, 0.035) : (d < 1.5 ? vec3(0.17, 0.10, 0.055) : (d < 2.7 ? vec3(0.30, 0.19, 0.10) : vec3(0.21, 0.17, 0.135))); ALBEDO = c * (0.55 + 0.9 * m.g) * fog_at(vec3(clamp(wpos.x, 1.0, g_size.x - 1.0), 0.0, clamp(wpos.z, 1.0, g_size.y - 1.0))); ROUGHNESS = 0.95; }
