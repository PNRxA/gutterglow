shader_type canvas_item;
// Last of all: the tooth of the paper, a little darker towards the corners.
uniform sampler2D shot : hint_screen_texture, filter_nearest, repeat_disable;
uniform sampler2D grain : filter_linear, repeat_enable;
uniform vec2 place = vec2(0.0);
uniform float scale = 1.0;

void fragment() {
	vec3 c = texture(shot, SCREEN_UV).rgb;
	vec2 p = FRAGCOORD.xy / (512.0 * scale);
	float g = texture(grain, p).r - 0.5 + 0.5 * (texture(grain, p * 1.7 + place).r - 0.5);
	// paint lies in the hollows, dark tones hide the paper
	c *= 1.0 + g * 0.20 * smoothstep(0.02, 0.35, max(c.r, max(c.g, c.b)));
	vec2 d = SCREEN_UV - 0.5;
	c *= 1.0 - 0.75 * dot(d, d) * dot(d, d) * 2.2;
	COLOR = vec4(c, 1.0);
}
