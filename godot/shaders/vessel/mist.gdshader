shader_type spatial;
render_mode unshaded, cull_disabled, blend_mix, depth_draw_never;
#include "common.gdshaderinc"
// Drifting banks of haze and the flood's beams. COLOR: r strength, g 1 = beam, b seed; UV over the sheet.
varying vec3 wp;
void vertex() { wp = VERTEX; }
void fragment() {
	vec3 cam = CAMERA_POSITION_WORLD;
	if (cam.y < 0.0) { discard; }
	float fade = smoothstep(0.0, 0.25, UV.x) * smoothstep(1.0, 0.75, UV.x) * smoothstep(0.0, 0.3, UV.y) * smoothstep(1.0, 0.6, UV.y);
	float a = texture(noise, vec3(wp.x * 0.055 + now * 0.012, wp.y * 0.11 - now * 0.004, COLOR.b + now * 0.010)).x;
	float b = texture(noise, vec3(wp.x * 0.17 + now * 0.03, wp.y * 0.26, COLOR.b * 3.0 - now * 0.02)).x;
	float k = smoothstep(0.34, 0.74, a * 0.65 + b * 0.35);
	vec3 c = air_colour(vec3(0.0)) * 1.9 + airlight(cam, wp) * 0.7 + vec3(0.004, 0.007, 0.008);
	if (COLOR.g > 0.5) {
		// a beam: UV.x across, UV.y away from the lamp
		float w = 1.0 - abs(UV.x * 2.0 - 1.0);
		float s = texture(noise, vec3(UV.x * 1.1, 0.0, COLOR.b + now * 0.01)).x;
		k = w * w * smoothstep(0.30, 0.7, s) * (1.0 - UV.y) * smoothstep(0.0, 0.05, UV.y) * (0.5 + 0.9 * a);
		c = vec3(0.16, 0.24, 0.24);
		fade = 1.0;
	}
	for (int i = 0; i < ln; i++) {
		vec3 q = lp[i].xyz - wp;
		c += lc[i] * 0.010 / (1.0 + dot(q, q) * 0.12);
	}
	ALBEDO = c;
	ALPHA = clamp(k * fade * COLOR.r, 0.0, 1.0);
}
