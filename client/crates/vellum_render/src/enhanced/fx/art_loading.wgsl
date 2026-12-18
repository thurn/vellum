// A slow shimmer over a card's art box while its scan is still loading. A soft pale band
// crosses the box on a diagonal every two seconds over a faint steady haze, and the whole
// fades out toward the box's edges so it never draws a hard rectangle. At time 0, the still
// that Reduce Motion freezes, the band lies across the middle of the box.
const VFX_ART_LOADING: u32 = 58u;
// Seconds per sweep. Divides the wrapped frame clock's 1000 seconds, so the loop never jumps.
const ART_LOADING_PERIOD: f32 = 2.0;

fn shade_art_loading(uv: vec2<f32>, time_s: f32, aspect: f32, tint: vec4<f32>) -> vec4<f32> {
    // Distance across the diagonal, in widths of the box, so the band leans the same way on
    // a box of any shape.
    let along = uv.x + (1.0 - uv.y) * aspect * 0.6;
    let span = 1.0 + aspect * 0.6;
    // The band starts in the middle at time 0 and runs past both ends, so it enters and leaves
    // unseen. Every loading card sweeps in step, so a hand of them reads as one shimmer.
    let phase = fract(time_s / ART_LOADING_PERIOD + 0.5);
    let centre = mix(-0.35, span + 0.35, phase);
    let band = exp(-pow((along - centre) / 0.3, 2.0));
    let haze = 0.18;
    // Soft all round, and gone a little inside the quad, so no side of it shows.
    let edge = (1.0 - smoothstep(0.6, 0.94, abs(uv.x * 2.0 - 1.0)))
        * (1.0 - smoothstep(0.45, 0.9, abs(uv.y * 2.0 - 1.0)));
    let light = (haze + 0.6 * band) * edge * tint.a;
    return vec4<f32>(tint.rgb * light, light);
}
