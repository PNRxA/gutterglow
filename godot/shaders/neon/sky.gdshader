shader_type spatial;
render_mode unshaded, cull_disabled, shadows_disabled, depth_draw_never;
#include "res://shaders/neon/air.gdshaderinc"
void vertex() {
	POSITION = vec4(VERTEX.xy, 0.0000001, 1.0);
}
void fragment() {
	vec3 d = normalize((INV_VIEW_MATRIX * vec4(-VIEW, 0.0)).xyz);
	vec3 c = haze(d);
	// slow banks of cloud, lit from the town below
	vec3 q = vec3(d.x * 5.0 + time * 0.012, d.y * 13.0, time * 0.02);
	float k = fbm(q + vec3(0.0, fbm(q * 1.7) * 1.4, 0.0));
	c *= 0.72 + 0.75 * smoothstep(0.30, 0.75, k);
	ALBEDO = c;
}
