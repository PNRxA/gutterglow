shader_type spatial;
render_mode unshaded, cull_disabled, blend_add, depth_draw_never, shadows_disabled;
// Threads, shards, stars, wings: things made of light. COLOR: hue, strength. UV.y: kind + across.
void fragment() {
	float kind = floor(UV.y);
	float v = fract(UV.y);
	float u = UV.x;
	vec2 q = vec2(u, v) * 2.0 - 1.0;
	vec3 h = COLOR.rgb;
	float e = COLOR.a;
	vec3 white = mix(h, vec3(1.0, 0.98, 0.92), 0.7);
	vec3 c = vec3(0.0);
	if (kind < 0.5) {
		float x = 1.0 - abs(q.y);
		c = h * smoothstep(0.0, 0.55, x) * 1.5 + white * smoothstep(0.55, 0.95, x) * 1.6 * smoothstep(0.25, 0.75, e);
	} else if (kind < 1.5) {
		// a shard: bright on the inner edge, a dark line engraved along it
		float line = smoothstep(0.10, 0.02, abs(v - 0.55)) * smoothstep(0.05, 0.25, u) * smoothstep(0.95, 0.75, u);
		c = h * (0.9 + 1.2 * v) + white * smoothstep(0.72, 1.0, v) * 1.6;
		c *= 1.0 - 0.8 * line;
	} else if (kind < 2.5) {
		float r = length(q);
		c = h * pow(max(1.0 - r, 0.0), 2.0) * 2.0;
	} else if (kind < 3.5) {
		// a burst: thin rays of different lengths
		float r = length(q);
		float a = atan(q.y, q.x);
		float ray = pow(abs(cos(a * 2.0)), 26.0) + 0.55 * pow(abs(cos(a * 3.0 + 0.6)), 40.0) + 0.4 * pow(abs(cos(a * 5.0 + 1.9)), 34.0);
		float k = max(1.0 - r, 0.0);
		float s = ray * k * k * 1.3 + exp(-r * r * 60.0) * 1.2 + exp(-r * 6.5) * 0.35 * k;
		c = h * s * 1.4 + white * (exp(-r * r * 160.0) * 1.6 + ray * pow(k, 5.0) * 1.0);
	} else {
		// a wing: u runs outwards
		vec2 p = vec2(u, v - 0.5);
		float rag = 0.035 * sin(u * 31.0) + 0.03 * sin(u * 57.0 + 1.0);
		float d = max(max(p.y - (0.06 + 0.42 * u - 0.10 * u * u), (-0.40 + 0.55 * u * u + rag) - p.y), u - 0.97);
		float vein = abs(fract(atan(p.y + 0.02, p.x + 0.05) * 3.2) - 0.5) * 2.0;
		float eye = abs(length(p - vec2(0.50, 0.03)) - 0.07);
		c = h * smoothstep(0.02, -0.03, d) * (0.45 + 0.9 * smoothstep(0.75, 1.0, vein) + 1.2 * smoothstep(-0.10, 0.0, d)) + white * smoothstep(0.035, 0.01, eye) * 0.9 * step(d, 0.0);
	}
	ALBEDO = c * e;
}
