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
	ALBEDO = sky_at(w, time);
}
