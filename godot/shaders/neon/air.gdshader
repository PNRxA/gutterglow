shader_type spatial;
render_mode unshaded, blend_add, cull_disabled, depth_draw_never, shadows_disabled;
// Light in the air. UV.x: 0 halo, 1 line, 2 sheet, 3..4 round glow.
void fragment() {
	float k = UV.x;
	float a;
	if (k > 2.5) {
		vec2 q = vec2((k - 3.0) * 2.0 - 1.0, UV.y);
		float r = min(dot(q, q), 1.0);
		a = (1.0 - r) * (1.0 - r) * 0.8;
	} else if (k > 1.5) {
		a = 1.0;
	} else {
		float y = clamp(abs(UV.y), 0.0, 1.0);
		a = k > 0.5 ? (1.0 - y * y) * 1.5 : pow(1.0 - y, 2.6) * 0.55;
	}
	ALBEDO = COLOR.rgb * COLOR.a * 2.0 * a;
	ALPHA = 1.0;
}
