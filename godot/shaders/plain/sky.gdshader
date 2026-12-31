shader_type spatial;
render_mode unshaded, cull_disabled, depth_draw_never, shadows_disabled;

void vertex() {
	POSITION = vec4(VERTEX.xy, 0.0000001, 1.0);
}

void fragment() {
	ALBEDO = vec3(mix(0.33, 0.14, smoothstep(0.0, 1.0, SCREEN_UV.y)));
}
