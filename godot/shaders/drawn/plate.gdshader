shader_type spatial;
// A painted sheet of the set. Falls back when something large happens; paint light of the fighters lies on it.
render_mode unshaded, cull_disabled, depth_test_disabled, depth_draw_never, blend_mix, fog_disabled;
uniform sampler2D tex : source_color, filter_linear_mipmap_anisotropic, repeat_disable;
uniform vec2 drift = vec2(0.0);
uniform float dark = 0.0;
uniform float takes = 1.0;
uniform float shown = 1.0;
// middle on the picture (0..1, aspect of the picture in z), strength in w
uniform vec4 lamp0 = vec4(0.0);
uniform vec4 lamp1 = vec4(0.0);
uniform vec3 paint0 = vec3(0.0);
uniform vec3 paint1 = vec3(0.0);

vec3 lamp(vec4 l, vec3 c, vec2 uv) {
	vec2 d = (uv - l.xy) * vec2(l.z, 1.0);
	return c * l.w * exp(-dot(d, d) * 9.0);
}

void fragment() {
	vec4 t = texture(tex, UV + drift);
	vec3 c = mix(t.rgb, vec3(dot(t.rgb, vec3(0.3, 0.6, 0.1))) * vec3(0.16, 0.12, 0.22), dark);
	c += (t.rgb + 0.02) * takes * (lamp(lamp0, paint0, SCREEN_UV) + lamp(lamp1, paint1, SCREEN_UV));
	ALBEDO = c;
	ALPHA = t.a * shown;
}
