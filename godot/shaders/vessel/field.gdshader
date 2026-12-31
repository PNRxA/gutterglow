shader_type spatial;
render_mode unshaded, cull_disabled, blend_add, depth_draw_never, depth_test_disabled;
// Loose liquid is first drawn as soft spots into its own picture; `fluid` turns the sum into one skin.
void fragment() {
	vec2 u = UV * 2.0 - 1.0;
	float k = max(1.0 - dot(u, u), 0.0);
	ALBEDO = COLOR.rgb * k * k * COLOR.a * 4.0;
	ALPHA = 1.0;
}
