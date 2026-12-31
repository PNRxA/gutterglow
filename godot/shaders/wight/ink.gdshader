shader_type spatial;
render_mode unshaded, cull_disabled, blend_mix, depth_draw_never, shadows_disabled;
// Black threads and scraps, moths, wet dust. COLOR as it is; UV.y: kind + across.
void fragment() {
	float kind = floor(UV.y);
	float v = fract(UV.y);
	float u = UV.x;
	vec2 q = vec2(u, v) * 2.0 - 1.0;
	float a = COLOR.a;
	vec3 c = COLOR.rgb;
	if (kind < 0.5) {
		a *= smoothstep(0.0, 0.5, 1.0 - abs(q.y));
	} else if (kind < 2.5) {
		a *= pow(max(1.0 - length(q), 0.0), 1.4);
	} else if (kind < 4.5) {
		vec2 p = vec2(u, v - 0.5);
		float rag = 0.035 * sin(u * 31.0) + 0.03 * sin(u * 57.0 + 1.0);
		float d = max(max(p.y - (0.06 + 0.42 * u - 0.10 * u * u), (-0.40 + 0.55 * u * u + rag) - p.y), u - 0.97);
		a *= smoothstep(0.03, -0.01, d);
	} else {
		// engraved cloth
		float l = abs(fract(v * 3.0 + u * 0.7) - 0.5) * 2.0;
		c += vec3(0.16, 0.16, 0.13) * smoothstep(0.80, 0.95, l) * smoothstep(0.0, 0.3, u) * smoothstep(1.0, 0.6, u);
	}
	ALBEDO = c;
	ALPHA = clamp(a, 0.0, 1.0);
}
