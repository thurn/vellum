// Pale smoke round a summoning-sick creature, shaped and moving as MTG Arena's dark smoke
// (`g_Oit-lEcs4` at 2:38, Mindspring Merfolk): a soft, translucent band of smoke that hugs the
// outside of the card's frame and churns slowly round it, billowing out further in some places
// than others, and leaving the art clear. The quad is the card grown by `SICKNESS_SMOKE_PAD`
// card widths on each side, as `kit_frame`'s `SICKNESS_SMOKE_PAD` grows it. The smoke starts on
// the card's black frame and fades within about 0.11 card widths of the edge.
const VFX_SUMMONING_SICKNESS: u32 = 42u;
// Matches kit_frame's SICKNESS_SMOKE_PAD.
const SICKNESS_SMOKE_PAD: f32 = 0.15;
const SICKNESS_TURN: f32 = 6.2831853;

fn shade_summoning_sickness(
    uv: vec2<f32>, time_s: f32, seed: f32, aspect: f32, tint: vec4<f32>
) -> vec4<f32> {
    let frame = highlight_frame(uv, aspect, SICKNESS_SMOKE_PAD);
    let p = frame.xy;
    // Measure distance in card widths. Sample the smoke profile more densely outside the
    // frame so the wisps fade sooner while the band next to the frame stays bright.
    let distance = highlight_sd_box(p, frame.zw, 0.045);
    let d = distance + 0.8 * max(distance, 0.0);
    if (d <= -0.03 || d >= 0.22) {
        return vec4<f32>(0.0);
    }
    // Two layers of smoke turn round the card in opposite directions, so their sum churns
    // rather than sliding round as one piece. The second is finer and stretched outward more,
    // so it also streaks the band into wisps. The 20 and 25 second turns divide the wrapped
    // frame clock's 1000 seconds, so the loop never jumps. Each layer is sampled on a circle
    // whose radius grows with the distance from the card, so puffs stretch outward.
    let angle = atan2(p.y, p.x);
    let ring = 1.2 + 5.0 * d;
    let a = angle - SICKNESS_TURN * (time_s / 20.0 + seed);
    let b = angle + SICKNESS_TURN * (time_s / 25.0);
    let near = vfx_fbm(vec2<f32>(cos(a), sin(a)) * ring + vec2<f32>(seed * 17.0, 2.0));
    let far = vfx_fbm(vec2<f32>(cos(b), sin(b)) * (2.5 + 16.0 * d) + vec2<f32>(5.2, 1.7));
    let smoke = 0.7 * near + 0.3 * far;
    // Thicker parts of the smoke reach farther past the frame, breaking the band into wisps.
    let reach = 0.1 + 0.1 * smoothstep(0.22, 0.6, smoke);
    let on_frame = smoothstep(-0.03, 0.0, d);
    let out = sqrt(1.0 - smoothstep(-0.01, reach, d));
    // The fine layer's streaks break the band into wisps, so it reads as smoke and not as a glow
    // or a selection outline.
    let thick = smoothstep(0.22, 0.6, smoke) * (0.55 + 0.45 * smoothstep(0.25, 0.65, far));
    let density = on_frame * out * (0.12 + 0.88 * thick);
    // Arena's smoke is dark on its light table. Vellum's table is dark, where black smoke can
    // reach at most about 2:1 contrast, so the smoke is pale (`tint`) and only a thin dark rim
    // next to the frame keeps it from merging with the card's own edge.
    let rim = 1.0 - smoothstep(0.0, 0.035, d);
    let alpha = max(min(density * 1.1, 0.88), 0.55 * rim * on_frame) * tint.a;
    // The thickest wisps catch more light, so the smoke has body and churns visibly.
    let lit = smoothstep(0.5, 0.85, near) * smoothstep(0.0, 0.04, d) * 0.6;
    let pale = mix(tint.rgb, vec3<f32>(0.86, 0.9, 0.96), lit);
    let color = mix(pale, vec3<f32>(0.02, 0.025, 0.04), rim);
    return vec4<f32>(color * alpha, alpha);
}
