shader_type spatial;
render_mode unshaded, cull_disabled, shadows_disabled;
// The fog behind everything, with slow banks in it and light that falls through cracks in the vault.
#include "res://shaders/wight/haze.gdshaderinc"
uniform float time = 0.0;
varying vec3 dir;

void vertex() {
	POSITION = vec4(VERTEX.xy, 0.0000001, 1.0);
	vec4 v = INV_PROJECTION_MATRIX * vec4(VERTEX.xy, 1.0, 1.0);
	dir = mat3(INV_VIEW_MATRIX) * (v.xyz / v.w);
}

void fragment() {
	vec3 d = dir / max(-dir.z, 0.05);
	vec3 w = CAMERA_POSITION_WORLD + d * (60.0 + CAMERA_POSITION_WORLD.z);
	vec3 c = haze_at(w * vec3(0.42, 0.42, 1.0) + vec3(0.0, 2.6, 0.0));
	float b = noise3(vec3(w.x * 0.05 + time * 0.05, w.y * 0.11, time * 0.04)) * 0.6 + noise3(vec3(w.x * 0.13 - time * 0.09, w.y * 0.27, 3.0)) * 0.4;
	c *= 0.45 + 1.0 * b;
	// shafts
	float s = w.x + (w.y - 30.0) * 0.32;
	float k = smoothstep(0.62, 0.95, noise3(vec3(s * 0.16, 1.0, time * 0.05))) + 0.6 * smoothstep(0.7, 0.95, noise3(vec3(s * 0.5, 5.0, time * 0.08)));
	c += vec3(0.085, 0.085, 0.045) * k * smoothstep(-6.0, 22.0, w.y) * (0.4 + 0.6 * b);
	ALBEDO = c;
}
