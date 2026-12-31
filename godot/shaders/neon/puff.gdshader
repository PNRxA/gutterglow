shader_type spatial;
render_mode unshaded, blend_mix, cull_disabled, depth_draw_never, shadows_disabled;
// Dust and smoke: COLOR.rg place in the noise, b age, a thickness.
#include "res://shaders/neon/air.gdshaderinc"
varying vec3 w;
void vertex() {
	w = VERTEX;
}
void fragment() {
	vec2 q = UV * 2.0 - 1.0;
	float r = length(q);
	float n = fbm(vec3(q * 1.6 + COLOR.rg * 40.0, COLOR.b * 2.2));
	float a = smoothstep(1.0, 0.1, r + (n - 0.5) * 1.5) * smoothstep(1.0, 0.75, r);
	float up = clamp(0.5 - q.y * 0.4 + (n - 0.5), 0.0, 1.0);
	ALBEDO = haze(vec3(0.0, 0.05, 0.0)) * (0.55 + 1.1 * up) + lamps(w, vec3(0.0, 0.0, 1.0)) * 0.10;
	ALPHA = a * COLOR.a;
}
