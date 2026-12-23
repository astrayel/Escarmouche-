shader_type spatial;
#include "common.gdshaderinc"
uniform vec3 base = vec3(1.0);
varying flat vec3 col;
varying vec3 wpos;
void vertex() { col = COLOR.rgb * base; wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz; }
void fragment() { ALBEDO = col * (0.6 + 0.6 * texture(g_noise, wpos.xz * 1.7).r) * fog_at(wpos); ROUGHNESS = 0.95; }
