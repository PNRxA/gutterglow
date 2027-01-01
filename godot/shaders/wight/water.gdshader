shader_type spatial;
render_mode unshaded, cull_disabled, shadows_disabled;
// Black water: it gives back what the picture shows above it, broken by slow rings.
#include "res://shaders/wight/haze.gdshaderinc"
uniform float time = 0.0;
uniform sampler2D screen : hint_screen_texture, filter_linear_mipmap;
varying vec3 w;
void vertex() {
	w = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
}
void fragment() {
	vec2 g = vec2(noise3(vec3(w.x * 0.9, w.z * 2.2, time * 0.5)), noise3(vec3(w.x * 0.5 + 9.0, w.z * 1.1, time * 0.35))) - 0.5;
	vec3 d = normalize(w - CAMERA_POSITION_WORLD);
	vec3 r = normalize(vec3(d.x + g.x * 0.10, -d.y + g.y * 0.05, d.z));
	// a mirror picture taken from the screen: the point 9 m along the mirrored ray
	vec4 p = PROJECTION_MATRIX * VIEW_MATRIX * vec4(w + r * (6.0 + max(-w.z, 0.0) * 0.5), 1.0);
	vec2 uv = p.xy / p.w * 0.5 + 0.5;
	uv.y = 1.0 - uv.y;
	float ok = smoothstep(0.0, 0.08, uv.x) * smoothstep(1.0, 0.92, uv.x) * smoothstep(0.0, 0.05, uv.y);
	vec3 c = mix(haze_at(vec3(w.x, 8.0, w.z)) * 0.6, textureLod(screen, clamp(uv, vec2(0.002), vec2(0.998)), 1.5).rgb, ok * 0.85);
	float fres = 0.25 + 0.75 * pow(clamp(1.0 - abs(d.y), 0.0, 1.0), 3.0);
	c = c * fres * 0.72 + vec3(0.004, 0.006, 0.005);
	c += vec3(0.10, 0.11, 0.08) * smoothstep(0.72, 0.80, noise3(vec3(w.x * 0.35, w.z * 3.0, time * 0.4))) * 0.35;
	c = mix(c, haze_at(vec3(w.x, -4.0, w.z)) * 0.9, haze_much(w) * 0.85);
	// no edge where it ends: the far water is fog
	c = mix(c, sky_at(behind(vec3(w.x, w.y + 1.0, w.z), CAMERA_POSITION_WORLD), time), smoothstep(-14.0, -70.0, w.z));
	ALBEDO = c;
	ALPHA = 1.0;
}
