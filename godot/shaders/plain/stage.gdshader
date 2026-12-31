shader_type spatial;
render_mode unshaded;

varying vec3 n;

void vertex() {
	n = NORMAL;
}

void fragment() {
	ALBEDO = COLOR.rgb * (0.55 + 0.75 * max(n.y, 0.0) + 0.1 * n.x);
}
