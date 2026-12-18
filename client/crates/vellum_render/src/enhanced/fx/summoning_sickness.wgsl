// Dark smoke round a summoning-sick creature, as MTG Arena draws it (`g_Oit-lEcs4` at 2:38,
// Mindspring Merfolk): a soft, translucent band of smoke that hugs the outside of the card's
// frame and churns slowly round it, billowing out further in some places than others, and
// leaving the art clear. The quad is the card grown by `SICKNESS_SMOKE_PAD` card widths on each
// side, as `kit_frame`'s `SICKNESS_SMOKE_PAD` grows it. The smoke starts on the card's black
// frame and ends at most 0.15 card widths out, inside the quad, so it needs no fade at the
// quad's edge.
const VFX_SUMMONING_SICKNESS: u32 = 42u;
// Matches kit_frame's SICKNESS_SMOKE_PAD.
const SICKNESS_SMOKE_PAD: f32 = 0.16;
const SICKNESS_TURN: f32 = 6.2831853;

fn shade_summoning_sickness(
    uv: vec2<f32>, time_s: f32, seed: f32, aspect: f32, tint: vec4<f32>
) -> vec4<f32> {
    let frame = highlight_frame(uv, aspect, SICKNESS_SMOKE_PAD);
    let p = frame.xy;
    // The distance past the card's edge in card widths, negative on the card.
    let d = highlight_sd_box(p, frame.zw, 0.045);
    if (d <= -0.03 || d >= 0.16) {
        return vec4<f32>(0.0);
    }
    // Two layers of smoke turn round the card in opposite directions, so their sum churns
    // rather than sliding round as one piece. The 20 and 25 second turns divide the wrapped
    // frame clock's 1000 seconds, so the loop never jumps. Each layer is sampled on a circle
    // whose radius grows with the distance from the card, so puffs stretch outward.
    let angle = atan2(p.y, p.x);
    let ring = 1.2 + 5.0 * d;
    let a = angle - SICKNESS_TURN * (time_s / 20.0 + seed);
    let b = angle + SICKNESS_TURN * (time_s / 25.0);
    let near = vfx_fbm(vec2<f32>(cos(a), sin(a)) * ring + vec2<f32>(seed * 17.0, 2.0));
    let far = vfx_fbm(vec2<f32>(cos(b), sin(b)) * (1.3 * ring) + vec2<f32>(5.2, 1.7));
    let smoke = 0.6 * near + 0.4 * far;
    // Where the smoke is thick it billows out up to 0.15 card widths, and where it is thin it
    // stays a narrow shadow along the frame.
    let reach = 0.085 + 0.065 * smoothstep(0.22, 0.6, smoke);
    let on_frame = smoothstep(-0.03, 0.0, d);
    let out = sqrt(1.0 - smoothstep(-0.01, reach, d));
    let density = on_frame * out * (0.3 + 0.7 * smoothstep(0.2, 0.7, smoke));
    let alpha = min(density * 1.05, 0.95) * tint.a;
    // The thickest wisps catch grey light, so the smoke has body on Vellum's dark table, where
    // dark smoke alone barely shows.
    let lit = smoothstep(0.45, 0.8, near) * smoothstep(0.0, 0.04, d) * 0.4;
    let color = mix(tint.rgb, vec3<f32>(0.36, 0.40, 0.46), lit);
    return vec4<f32>(color * alpha, alpha);
}
