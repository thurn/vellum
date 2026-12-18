// Procedural Enhanced-tier victory and defeat banner VFX (`Vfx::ResultBanner`).
//
// A thin horizontal flare flashes across the screen, then three concentric rings open outward
// from the title's middle, one after another, while the title fades in. The flare and the rings
// hold for about a second and a half and fade. Arena raises a spiked emblem at this point;
// Vellum draws its own rings instead, so that it shows no Wizards of the Coast mark. Both take
// the tint (gold for a victory, violet for a defeat). The quad is wide and short, centered on
// the title, and `t` is the seconds since the banner appeared. Zero texture samples.

const VFX_RESULT_BANNER: u32 = 37u;

const BLOOM_GAIN_RESULT_BANNER: f32 = 0.34;

// When the flare and rings start to fade, and when they are gone, in seconds.
const RESULT_FADE_FROM: f32 = 1.3;
const RESULT_FADE_TO: f32 = 1.9;

// The thin flare: a Gaussian band across the quad that spreads sideways in the first 0.15 s, is
// at its brightest as it opens and settles to a steady glow.
fn result_flare(p: vec2<f32>, t: f32) -> f32 {
    let spread = smoothstep(0.0, 0.15, t);
    let reach = 0.44 * spread;
    let along = 1.0 - smoothstep(0.0, reach, abs(p.x));
    let band = exp(-(p.y * p.y) / (2.0 * 0.011 * 0.011));
    let haze = exp(-(p.y * p.y) / (2.0 * 0.045 * 0.045)) * 0.6;
    let flash = 1.0 + 1.4 * exp(-t * 7.0);
    let fade = 1.0 - smoothstep(RESULT_FADE_FROM, RESULT_FADE_TO, t);
    return (band + haze) * along * along * flash * fade * step(0.0, t);
}

// The innermost ring's radius as a share of the quad's width, and the step to each next one.
// The outermost (0.126) stays inside the quad's soft edge, which starts at 0.8 of its half
// height (0.144 at the 0.36 aspect).
const RESULT_RING_INNER: f32 = 0.058;
const RESULT_RING_STEP: f32 = 0.034;

// Three concentric rings drawn as soft strokes. Each opens from 0.55 of its radius over 0.3 s,
// easing out, the inner one first and each next 0.06 s later, so all are open by 0.52 s. A
// brighter arc turns slowly round each ring, the rings turning opposite ways, and the outer
// rings are thinner and fainter.
fn result_rings(p: vec2<f32>, t: f32) -> f32 {
    let r = length(p);
    let angle = atan2(p.y, p.x);
    var rings = 0.0;
    for (var i = 0; i < 3; i++) {
        let k = f32(i);
        let open = smoothstep(0.0, 1.0, clamp((t - 0.1 - 0.06 * k) / 0.3, 0.0, 1.0));
        let eased = 1.0 - (1.0 - open) * (1.0 - open);
        let radius = (RESULT_RING_INNER + RESULT_RING_STEP * k) * (0.55 + 0.45 * eased);
        let width = 0.0022 - 0.0004 * k;
        let d = r - radius;
        let stroke = exp(-(d * d) / (2.0 * width * width));
        let turn = select(-1.0, 1.0, i % 2 == 0);
        let arc = 0.7 + 0.3 * cos(angle - turn * 1.6 * t + 2.1 * k);
        rings += stroke * arc * open * (1.0 - 0.2 * k);
    }
    // Dimmer across the title's band, so the strokes behind the letters do not cross them at
    // full strength.
    let title = 1.0 - 0.6 * exp(-(p.y * p.y) / (2.0 * 0.02 * 0.02));
    let env = 1.0 - smoothstep(RESULT_FADE_FROM, RESULT_FADE_TO, t);
    return clamp(rings * 0.8 * title, 0.0, 1.0) * env;
}

fn shade_result_banner(
    uv: vec2<f32>,
    t: f32,
    seed: f32,
    aspect: f32,
    tint: vec4<f32>,
) -> vec4<f32> {
    let p = (uv - vec2<f32>(0.5)) * vec2<f32>(1.0, max(aspect, 0.1));
    let edge = vfx_quad_edge(uv, 0.80);
    let flare = result_flare(p, t);
    let rings = result_rings(p, t);
    // A dark band under the flare keeps the glow readable over the dimmed table.
    let body_alpha = clamp(flare * 0.30 + rings * 0.18, 0.0, 0.6) * edge * tint.a;
    let hot = mix(tint.rgb, vec3<f32>(1.0), 0.55);
    let add_rgb = (tint.rgb * (flare * 0.7 + rings * 0.5) + hot * (flare * 0.35 + rings * 0.4))
        * edge * tint.a;
    return vec4<f32>(tint.rgb * body_alpha * 0.5 + add_rgb, body_alpha);
}
