shader_type spatial;
// A drawing on its sheet. Strong paint is a little brighter than paper can be, so that the camera's glow finds it.
render_mode unshaded, cull_disabled, depth_test_disabled, depth_draw_never, blend_mix, fog_disabled;
uniform sampler2D tex : source_color, filter_linear, repeat_disable;
uniform float glow = 0.55;
uniform bool screen = false;

void vertex() {
	if (screen) {
		POSITION = vec4(VERTEX.xy, 0.5, 1.0);
	} else {
		POSITION = PROJECTION_MATRIX * MODELVIEW_MATRIX * vec4(VERTEX, 1.0);
	}
}

void fragment() {
	vec4 t = texture(tex, UV);
	float hi = max(t.r, max(t.g, t.b));
	float lo = min(t.r, min(t.g, t.b));
	float e = smoothstep(0.45, 0.95, hi) * smoothstep(0.02, 0.45, hi - lo * 0.9);
	ALBEDO = t.rgb * (1.0 + glow * e);
	ALPHA = t.a;
}
