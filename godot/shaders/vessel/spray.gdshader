shader_type spatial;
render_mode unshaded, cull_disabled, blend_mix, depth_draw_never;
#include "common.gdshaderinc"
// Clear water thrown up, mist of rain on shoulders, breath of steam. COLOR.a strength, COLOR.r: 0 droplet, 1 mist, 0.5 spark of the cutting torch, COLOR.g seed
varying vec3 wp;
void vertex() { wp = VERTEX; }
void fragment() {
	vec3 cam = CAMERA_POSITION_WORLD;
	if (cam.y < 0.0 && wp.y < 0.0) { discard; }
	vec2 u = UV * 2.0 - 1.0;
	float r = length(u);
	vec3 c = vec3(0.13, 0.165, 0.165) + min(airlight(cam, wp), vec3(0.4));
	for (int i = 0; i < ln; i++) {
		vec3 q = lp[i].xyz - wp;
		c += lc[i] * 0.10 / (0.3 + dot(q, q));
	}
	float a;
	if (COLOR.r > 0.3 && COLOR.r < 0.7) {
		ALBEDO = mix(vec3(5.0, 1.5, 0.25), vec3(3.0, 4.0, 5.0), COLOR.g);
		float k = max(1.0 - r, 0.0);
		ALPHA = clamp(COLOR.a * mix(1.0 - r * r, k * k * 1.6 + exp(-abs(u.x) * 14.0) * k * 0.5, COLOR.g), 0.0, 1.0);
	} else {
	if (COLOR.r < 0.5) {
		a = smoothstep(1.0, 0.6, r);
		c *= 0.5 + 2.2 * smoothstep(0.45, 0.0, length(u - vec2(0.25, 0.3)));
	} else {
		float n = texture(noise, vec3(UV * 0.7 + COLOR.g * 5.0, now * 0.25 + COLOR.g)).x * 0.6 + texture(noise, vec3(UV * 2.1 + COLOR.g * 9.0, now * 0.4)).x * 0.4;
		a = smoothstep(1.0, 0.1, r) * smoothstep(0.36, 0.72, n);
	}
	ALBEDO = c;
	ALPHA = clamp(a * COLOR.a, 0.0, 1.0);
	}
}
