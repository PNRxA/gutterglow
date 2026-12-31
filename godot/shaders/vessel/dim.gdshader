shader_type spatial;
render_mode unshaded, cull_disabled, blend_mix, depth_draw_never, depth_test_disabled;
// Darker towards the corners.
void vertex() { POSITION = vec4(VERTEX.xy, 1.0, 1.0); }
void fragment() {
	vec2 u = (SCREEN_UV - vec2(0.5, 0.54)) * vec2(1.0, 0.92);
	ALBEDO = vec3(0.001, 0.002, 0.003);
	ALPHA = smoothstep(0.30, 0.78, length(u)) * 0.72;
}
