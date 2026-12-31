shader_type spatial;
render_mode unshaded, cull_disabled, blend_mul, depth_test_disabled, depth_draw_never, shadows_disabled;
// Darker corners and the grain of a print.
uniform float time = 0.0;
void vertex() {
	POSITION = vec4(VERTEX.xy, 0.9999, 1.0);
}
float h(vec2 p) {
	vec3 q = fract(vec3(p.xyx) * 0.1031);
	q += dot(q, q.yzx + 33.33);
	return fract((q.x + q.y) * q.z);
}
void fragment() {
	vec2 q = SCREEN_UV * 2.0 - 1.0;
	float v = 1.0 - 0.55 * smoothstep(0.45, 1.75, dot(q * vec2(0.95, 1.0), q));
	float g = h(floor(FRAGCOORD.xy / 1.5) + floor(time * 12.0) * 17.0);
	ALBEDO = vec3(v * (0.94 + 0.10 * g));
}
