shader_type spatial;
render_mode cull_disabled;
#include "common.gdshaderinc"
varying vec3 wpos;
varying flat vec3 col;
void vertex() { col = COLOR.rgb; float k = UV.x; float t = TIME * 5.0 + MODEL_MATRIX[3].x; VERTEX.z += sin(k * 6.5 - t) * 0.17 * k; VERTEX.y += sin(k * 3.0 - t * 0.6) * 0.06 * k - k * k * 0.12; NORMAL = normalize(vec3(-cos(k * 6.5 - t) * 0.6 * k, 0.0, 1.0)); wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz; }
void fragment() { float w = step(0.36, UV.y) * step(UV.y, 0.64); vec3 c = mix(col, vec3(0.80, 0.76, 0.66), w); ALBEDO = c * (0.85 + 0.15 * texture(g_noise, UV * 2.0).r) * fog_at(wpos); ROUGHNESS = 0.9; if (!FRONT_FACING) { NORMAL = -NORMAL; } BACKLIGHT = ALBEDO * 0.4; }
