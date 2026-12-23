// The fire of a Saga's scroll, in the Saga's color. Zero texture samples; `t` is its progress, 0
// to 1.
//
// Style 0 plays as the scroll's last chapter ability leaves the stack (`9NBkUDWlVXc` 35:04.5 to
// 35:05.3): tendrils of fire over the parchment, a ragged hot front that eats it from its edges,
// and long level streaks that outlast it. The client cuts the picture along the front.
//
// Style 1 plays as the scroll appears (35:02.4 to 35:02.8): the same tendrils over the rolls
// before they part.

const VFX_SCROLL_BURN: u32 = 69u;

// Must match `SCROLL_BURN_PAD` and `SCROLL_BURN_CUT` in `kit_frame::frame::vfx`.
const SCROLL_BURN_PAD: f32 = 0.45;
const SCROLL_BURN_CUT: f32 = 0.65;

fn shade_scroll_burn(uv: vec2<f32>, t: f32, seed: f32, aspect: f32, tint: vec4<f32>, style: u32) -> vec4<f32> {
    let frame = highlight_frame(uv, aspect, SCROLL_BURN_PAD);
    let p = frame.xy;
    let burns = style == 0u;
    let kept = select(vec2<f32>(1.0, 0.16), vec2<f32>(1.0 - min(t / SCROLL_BURN_CUT, 1.0)), burns);
    let d = highlight_sd_box(p, frame.zw * kept, 0.0);

    // Tendrils: the thin ridges of a slowly turning noise, over the scroll and a little past it.
    let n = vfx_fbm(p * vec2<f32>(3.4, 4.2) + vec2<f32>(seed * 31.0 + t * 0.7, -t * 1.6));
    let ridge = 1.0 - smoothstep(0.0, 0.075, abs(n - 0.47));
    let near = 1.0 - smoothstep(0.02, 0.24, d);
    let glow = 1.0 - smoothstep(0.0, 0.26, abs(n - 0.47));
    let life = select(
        1.0 - smoothstep(0.45, 1.0, t),
        smoothstep(0.0, 0.14, t) * (1.0 - smoothstep(0.55, 0.85, t)),
        burns,
    );
    let tendrils = (ridge * 0.95 + glow * 0.28) * near * life;

    // The front licks outward from the cut, so that the cut stays covered.
    let lick = vfx_noise(p * 17.0 + vec2<f32>(seed * 7.0, -t * 9.0));
    let front = (1.0 - smoothstep(0.0, 0.03 + 0.09 * lick, d)) * smoothstep(-0.05, -0.008, d);
    let fire = front * smoothstep(0.02, 0.12, t) * (1.0 - smoothstep(0.55, 0.72, t));

    // Streaks lie level in lanes, thin at both ends, and drift outward as they fade.
    let along = p.y * 13.0 + 0.16 * sin(p.x * 5.0 + seed);
    let lane = floor(along);
    let h = vfx_hash(vec2<f32>(lane * 1.7 + 3.1, seed * 13.0));
    let origin = (h - 0.5) * (0.5 + 0.7 * t);
    let far = abs(p.x - origin) / (0.18 + 0.30 * fract(h * 7.0));
    let thin = 0.10 * (1.0 - smoothstep(0.2, 1.0, far));
    let line = (1.0 - smoothstep(thin * 0.4, thin + 0.03, abs(fract(along) - 0.5))) * step(far, 1.0);
    let streaks = line * step(0.3, h) * smoothstep(0.30, 0.50, t) * (1.0 - smoothstep(0.70, 1.0, t));

    let burning = select(0.0, max(fire, streaks), burns);
    let light = clamp(max(tendrils, burning), 0.0, 1.0);
    let alpha = light * tint.a * vfx_quad_edge(uv, 0.5);
    let hot = mix(tint.rgb, vec3<f32>(1.0, 0.98, 0.90), clamp(light * light * 0.6, 0.0, 1.0));
    return vec4<f32>(hot * alpha, alpha * 0.8);
}
