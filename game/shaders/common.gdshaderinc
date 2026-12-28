global uniform sampler2D g_fog : filter_linear, repeat_disable;
global uniform sampler2D g_height : filter_linear, repeat_disable;
global uniform sampler2D g_marks : filter_linear, repeat_disable;
global uniform sampler2D g_noise : filter_linear_mipmap, repeat_enable;
global uniform vec2 g_size;
float height_at(vec2 p) { return textureLod(g_height, (p + 0.5) / (g_size + 1.0), 0.0).r; }
// Nature du sol, rang dans `map::g`.
int soil_of(float r) { return int(r * 15.9375 + 0.5); }
float fog_at(vec3 w) { float f = texture(g_fog, w.xz / g_size).r; return mix(0.14, 1.0, f); }
vec3 team_tint(vec3 c, vec3 team, float mask) { return mix(c, dot(c, vec3(0.3333)) * 2.6 * team, mask); }
// a : 0 neuf, 1 carbonisé
vec3 burn(vec3 c, float a, vec3 p) { float n = texture(g_noise, p.xz * 0.23 + p.y * 0.17).r; return mix(c, vec3(0.022, 0.019, 0.017) + 0.05 * vec3(0.9, 0.5, 0.3) * smoothstep(0.55, 0.9, n), clamp(a * 1.5 - n * 0.55, 0.0, 0.94)); }
