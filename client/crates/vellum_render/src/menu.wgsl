// Amethyst surfaces are front-facing. All distances, including the light and
// shadow reach, are in logical points until the final projection.
struct Face {
    @location(0) bounds: vec4<f32>,
    @location(1) rect: vec4<f32>,
    @location(2) shape: vec4<f32>,
    @location(3) state: vec4<f32>,
    @location(4) base: vec4<f32>,
    @location(5) projection: vec4<f32>,
    @location(6) light: vec4<f32>,
    @location(7) ripple: vec4<f32>,
}

struct Surface {
    @builtin(position) position: vec4<f32>,
    @location(0) point: vec2<f32>,
    @location(1) @interpolate(flat) extent: vec2<f32>,
    @location(2) @interpolate(flat) shape: vec4<f32>,
    @location(3) @interpolate(flat) state: vec4<f32>,
    @location(4) @interpolate(flat) base: vec4<f32>,
    @location(5) @interpolate(flat) light: vec4<f32>,
    @location(6) uv: vec2<f32>,
    @location(7) @interpolate(flat) texel: vec2<f32>,
    @location(8) @interpolate(flat) ripple: vec4<f32>,
}

fn quad(face: Face, i: u32, offset: vec2<f32>) -> Surface {
    let corner = array<vec2<f32>, 6>(
        vec2<f32>(0, 0), vec2<f32>(1, 0), vec2<f32>(0, 1),
        vec2<f32>(0, 1), vec2<f32>(1, 0), vec2<f32>(1, 1));
    let reach = select(20.0, 45.0, face.shape.z == 0.0);
    let low = max(face.rect.xy + offset - reach, face.bounds.xy);
    let high = min(face.rect.xy + offset + face.rect.zw + reach, face.bounds.zw);
    let point = mix(low, max(low, high), corner[i]);
    let clip = point * face.projection.xy + face.projection.zw;
    let half_size = face.rect.zw * 0.5;
    let center = face.rect.xy + half_size;
    let light = vec4<f32>(face.light.xy - center, face.light.zw);
    let texel = face.projection.xy * vec2<f32>(0.5, -0.5);
    let ripple = vec4<f32>(face.ripple.xy - center, face.ripple.zw);
    return Surface(vec4<f32>(clip, 0.0, 1.0), point - center - offset,
        half_size, face.shape, face.state, face.base, light, point * texel, texel, ripple);
}

@vertex
fn vs(face: Face, @builtin(vertex_index) i: u32) -> Surface {
    return quad(face, i, vec2<f32>(0.0));
}

fn distance_to_edge(p: vec2<f32>, extent: vec2<f32>, radius: f32) -> f32 {
    let q = abs(p) - extent + radius;
    return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - radius;
}

// The analytic shadow a face raised `lift` points casts on whatever lies under it: a tight
// contact line at its edge and a penumbra, offset down and right, that widens as it rises.
// `d` is the distance from `p` to the face's edge.
fn lifted_shadow(p: vec2<f32>, h: vec2<f32>, radius: f32, d: f32, lift: f32) -> f32 {
    let shifted = p - vec2<f32>(0.34, 1.08) * lift;
    let distance = max(0.0, distance_to_edge(shifted, h, radius));
    let contact = 0.32 * exp2(-max(d, 0.0) / 2.0);
    return min(0.73, contact + 0.46 * exp2(-distance / (1.2 + lift)));
}

fn spot(delta: vec2<f32>, size: vec2<f32>) -> f32 {
    let offset = delta / size;
    return exp2(-dot(offset, offset));
}

// Besides the pointer's own light, a press is the only light on a control: a
// ring spreads from where it landed to the farthest corner of the face and
// leaves a fading wash behind it. A negative progress draws none.
fn ripple(s: Surface) -> f32 {
    let progress = s.ripple.z;
    let origin = s.ripple.xy;
    let reach = length(abs(origin) + s.extent);
    let eased = 1.0 - (1.0 - progress) * (1.0 - progress);
    let width = 5.0 + 14.0 * progress;
    let offset = (length(s.point - origin) - reach * eased) / width;
    let ring = exp2(-offset * offset);
    let wash = 0.4 * (1.0 - smoothstep(-1.0, 0.0, offset));
    let fade = (1.0 - progress) * (1.0 - progress);
    return select(0.0, (ring + wash) * fade, progress >= 0.0);
}

@fragment
fn fs(surface: Surface) -> @location(0) vec4<f32> {
    let p = surface.point;
    let h = surface.extent;
    let uv = 0.5 * (p / h + 1.0);
    let radius = min(surface.shape.x, min(h.x, h.y));
    let elevation = surface.shape.y;
    let panel = surface.shape.z == 0.0;
    let field = surface.shape.z == 2.0;
    let popup = surface.shape.z == 3.0;
    // The violet emphasis of a lit primary button or field, and the neutral rise of any other
    // lit button (`instance` in `menu.rs` writes 1 and -1).
    let emphasis = max(surface.state.x, 0.0);
    let raised = max(-surface.state.x, 0.0);
    let focus = surface.state.y;
    let disabled = surface.state.z;
    let compression = surface.state.w;
    let d = distance_to_edge(p, h, radius);
    let pixel = max(fwidth(p.x), 0.001);
    let inside = clamp(0.5 - d / pixel, 0.0, 1.0);
    let rim_width = select(1.5, 2.5, panel) + 0.55 * focus - 0.50 * compression;
    let rim = clamp(0.5 + (d + rim_width) / pixel, 0.0, 1.0);
    let inset = select(0.0, 1.0 - smoothstep(0.2, 0.95, abs(d + 7.0)), panel);

    // No light lies at a fixed place on the sheet or the rim: the pointer's
    // light and a press's ripple, below, are the only highlights.
    let grain = fract(52.982 * fract(dot(surface.position.xy, vec2<f32>(0.06711, 0.00584))));
    let grain_gain = 0.012 * (grain - 0.5);
    let shade = select(1.03 - 0.40 * uv.y, 1.05 - 0.16 * uv.y, panel || popup);
    var ink = surface.base.rgb * (shade - select(0.0, 0.12, field));
    ink += grain_gain;
    ink += vec3<f32>(0.05, 0.04, 0.08) * exp2(-abs(d + 2.0) / 4.0);
    ink *= (1.0 - 0.34 * disabled) * (1.0 - 0.42 * compression);
    let silver = vec3<f32>(0.80, 0.80, 0.85);
    let violet = vec3<f32>(0.54, 0.37, 1.0);
    let unlit = silver * (0.74 + 0.18 * uv.y) * (1.0 + 0.22 * raised);
    let edge = mix(unlit, vec3<f32>(0.81, 0.73, 1.0), 0.7 * emphasis);
    ink = mix(ink, silver, inset * 0.32);
    ink = mix(ink, edge, rim * (1.0 - 0.45 * disabled));

    // The penumbra grows as a face rises. Only a small strip outside the
    // rounded edge receives violet spill. The inner half falls off faster.
    let lift = select(elevation, 8.0, panel);
    let shadow = lifted_shadow(p, h, radius, d, lift);
    let reach = (3.2 + 0.53 * lift) * (1.0 - 0.48 * compression);
    // The pointer's light brightens the rim near the pointer and a soft pool
    // on the face of the control under it. A panel or popup behind the
    // controls takes no pool. Only the lit control takes any of that light, so
    // hovering one button never tints the button beside it. The halo of a
    // hovered or focused control stays faint, so the pointer's light reads
    // above it. A button that is not the primary takes the light in silver.
    let control = !(panel || popup);
    let reached = select(1.0, emphasis + raised, control);
    let local = surface.light.z * spot(p - surface.light.xy, vec2<f32>(55.0)) * reached;
    let pool = surface.light.z * spot(p - surface.light.xy, vec2<f32>(80.0)) * (1.0 - disabled);
    let tone = mix(violet, silver, raised);
    ink += mix(vec3<f32>(0.16, 0.12, 0.30), vec3<f32>(0.12, 0.13, 0.16), raised) * pool
        * select(0.0, emphasis + raised, control);
    ink += mix(vec3<f32>(0.36, 0.27, 0.66), vec3<f32>(0.30, 0.31, 0.36), raised) * ripple(surface)
        * select(0.0, 1.0, control);
    let glow = emphasis * (1.0 - 0.52 * compression) * (0.18 * exp2(-abs(d) / reach) + 0.17 * exp2(-abs(d) / 1.8));
    let shine = 0.30 * local * exp2(-abs(d) / 2.0) * (1.0 - disabled);
    let emission = violet * glow + tone * shine + vec3<f32>(shine * 0.45);
    let opacity = inside + (1.0 - inside) * shadow;
    let fade = 1.0 - smoothstep(12.0, select(20.0, 45.0, panel), d);
    return vec4<f32>(ink * inside + emission, opacity) * surface.shape.w * fade;
}
