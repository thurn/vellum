// Amethyst / Nebula surfaces are front-facing. All distances, including the light and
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

// ---- Nebula design system shared WGSL shader library ----

fn nebula_variant(base_w: f32) -> i32 {
    return i32(floor(base_w * 0.5));
}

fn nebula_is_bare(base_w: f32) -> bool {
    let v = floor(base_w * 0.5);
    return (base_w - v * 2.0) > 0.5;
}

fn nebula_srgb(linear: vec3<f32>) -> vec3<f32> {
    let c = max(linear, vec3<f32>(0.0));
    return select(
        1.055 * pow(c, vec3<f32>(1.0 / 2.4)) - 0.055,
        12.92 * c,
        c < vec3<f32>(0.0031308),
    );
}

fn neb_hash21(p_in: vec2<f32>) -> f32 {
    var p = fract(p_in * vec2<f32>(234.34, 435.345));
    p += dot(p, p + 34.23);
    return fract(p.x * p.y);
}

fn neb_hash22(p: vec2<f32>) -> vec2<f32> {
    var p3 = fract(vec3<f32>(p.x, p.y, p.x) * vec3<f32>(0.1031, 0.1030, 0.0973));
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.xx + p3.yz) * p3.zy);
}

fn neb_noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    let a = neb_hash21(i);
    let b = neb_hash21(i + vec2<f32>(1.0, 0.0));
    let c = neb_hash21(i + vec2<f32>(0.0, 1.0));
    let d = neb_hash21(i + vec2<f32>(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

fn neb_fbm(p_in: vec2<f32>) -> f32 {
    var p = p_in;
    var v = 0.0;
    var a = 0.5;
    let rot = mat2x2<f32>(0.8, -0.6, 0.6, 0.8);
    for (var i = 0; i < 4; i++) {
        v += a * neb_noise(p);
        p = rot * p * 2.02 + vec2<f32>(17.1, 31.7);
        a *= 0.5;
    }
    return v;
}

// Analytical multi-neighbor Worley starfield layer (zero texture fetches, sharp at any DPI).
fn neb_star_layer(uv: vec2<f32>, scale: f32, t: f32, seed: f32, spike_gain: f32) -> vec3<f32> {
    let gv = fract(uv * scale) - 0.5;
    let id = floor(uv * scale);
    var col = vec3<f32>(0.0);
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let offs = vec2<f32>(f32(x), f32(y));
            let cell_id = id + offs;
            let rnd = neb_hash22(cell_id + seed);
            let n = neb_hash21(cell_id * 1.37 + seed * 7.1);
            let star_pos = offs + (rnd - 0.5) * 0.78;
            let d_vec = gv - star_pos;
            let d = length(d_vec);

            let mag = pow(max(n, 0.0001), 3.1);
            let twinkle = 0.74 + 0.26 * sin(t * (1.35 + rnd.x * 2.8) + rnd.y * 6.28318);
            let size = mix(0.022, 0.078, mag);

            let core = exp(-dot(d_vec, d_vec) / max(size * size * 0.22, 0.00005));
            let halo = smoothstep(0.46, 0.0, d) * (0.011 / (d + 0.032)) * mag;

            var spikes = 0.0;
            if mag > 0.40 && spike_gain > 0.01 {
                let sx = exp(-abs(d_vec.x) * 34.0) * exp(-abs(d_vec.y) * 5.0);
                let sy = exp(-abs(d_vec.y) * 34.0) * exp(-abs(d_vec.x) * 5.0);
                spikes = (sx + sy) * (mag - 0.34) * 1.15 * spike_gain;
            }

            // Linear star temperatures: cool ice-blue, pure starlight ivory, soft lavender, warm rose.
            var s_col = mix(vec3<f32>(0.70, 0.62, 1.0), vec3<f32>(0.58, 0.84, 1.0), rnd.x);
            s_col = mix(s_col, vec3<f32>(1.0, 0.88, 0.76), smoothstep(0.72, 1.0, rnd.y));
            s_col = mix(s_col, vec3<f32>(0.90, 0.46, 1.0), smoothstep(0.84, 1.0, n));

            col += s_col * (core * (0.38 + mag * 1.45) + halo + spikes) * twinkle;
        }
    }
    return col;
}

struct SpacetimeField {
    warp: vec2<f32>,
    caustic: f32,
    wave_energy: f32,
    hole_shade: f32,
}

fn neb_spacetime(s: Surface, is_primary: bool, variant: i32) -> SpacetimeField {
    var out = SpacetimeField(vec2<f32>(0.0), 0.0, 0.0, 0.0);
    let p = s.point;
    let h = s.extent;
    let min_dim = min(h.x, h.y) * 2.0;
    let tier_gain = select(0.62, 1.0, is_primary);

    var base_amp = 15.0;
    var wave_width = 22.0;
    var wave_freq = 0.17;
    var swirl_amt = 0.14;

    if variant == 2 {
        // Astral Glass: crisp multi-harmonic caustic ripple.
        base_amp = 13.5;
        wave_width = 19.0;
        wave_freq = 0.23;
        swirl_amt = 0.06;
    } else if variant == 3 {
        // Void Singularity: strong Kerr frame-dragging vortex + shockwave.
        base_amp = 22.0;
        wave_width = 20.0;
        wave_freq = 0.19;
        swirl_amt = 0.72;
    } else if variant == 4 {
        // Celestial Silk: broad, serene metric swell.
        base_amp = 11.0;
        wave_width = 34.0;
        wave_freq = 0.10;
        swirl_amt = 0.04;
    }

    // 1. Live press gravity well while button is compressed (`s.state.w > 0`).
    let hold = s.state.w;
    if hold > 0.005 {
        let well_origin = select(vec2<f32>(0.0), s.ripple.xy, s.ripple.z >= 0.0);
        let dp = p - well_origin;
        let dist = length(dp);
        let dir = dp / max(dist, 0.001);
        let tang = vec2<f32>(-dir.y, dir.x);
        let well_r = max(min_dim * 0.9, 26.0);
        let norm_d = dist / well_r;
        let pull = exp(-norm_d * norm_d * 2.1) * norm_d;
        let strength = hold * tier_gain;

        out.warp += (dir * (-15.0 * pull) + tang * (swirl_amt * 17.0 * pull)) * strength;
        let einstein_ring = exp(-pow((norm_d - 0.36) * 4.4, 2.0));
        out.caustic += einstein_ring * 0.45 * strength;
        out.wave_energy += einstein_ring * 0.38 * strength;

        let core_dark = exp(-norm_d * norm_d * 13.0) * strength;
        out.hole_shade += core_dark * select(0.22, 0.65, variant == 3);
    }

    // 2. Expanding spacetime ripple from click origin (`s.ripple.z` in 0..1).
    let progress = s.ripple.z;
    if progress >= 0.0 && progress < 1.0 {
        let origin = s.ripple.xy;
        let dp = p - origin;
        let dist = length(dp);
        let dir = dp / max(dist, 0.001);
        let tang = vec2<f32>(-dir.y, dir.x);

        let reach = length(abs(origin) + h) * 1.15;
        let eased = 1.0 - pow(max(1.0 - progress, 0.0001), 2.1);
        let radius = reach * eased;
        let d = dist - radius;
        let dyn_w = wave_width * (0.72 + progress * 0.85);
        let env = exp(-(d * d) / (dyn_w * dyn_w));
        let fade = pow(max(1.0 - progress, 0.0001), 1.35) * smoothstep(0.0, 0.05, progress);
        let power = env * fade * tier_gain;

        let wave = sin(d * wave_freq);
        let lens = cos(d * wave_freq * 0.88);
        out.warp += dir * (wave * base_amp * power);
        out.warp += tang * (lens * base_amp * swirl_amt * power);

        let crest = max(0.0, lens) * power;
        let crest_gain = select(0.85, 1.30, variant == 2 || variant == 3);
        out.caustic += crest * crest_gain;
        out.wave_energy += power * (0.50 + 0.50 * abs(lens));

        // Secondary trailing harmonic in Deep Amethyst (1) & Astral Glass (2).
        if variant == 1 || variant == 2 {
            let d2 = dist - radius * 0.72;
            let env2 = exp(-(d2 * d2) / (dyn_w * dyn_w * 0.52));
            let p2 = env2 * fade * 0.42 * tier_gain;
            out.warp += dir * (sin(d2 * wave_freq * 1.35) * base_amp * 0.55 * p2);
            out.caustic += max(0.0, cos(d2 * wave_freq * 1.35)) * p2 * 0.65;
        }
    }

    return out;
}

// Samples the linear-light Nebula cosmos (clouds + 4-layer parallax starfield + caustics).
fn neb_sample_cosmos(
    s: Surface,
    warp: vec2<f32>,
    caustic: f32,
    is_primary: bool,
    variant: i32,
    hover_amt: f32,
) -> vec3<f32> {
    var p = s.point;
    let h = s.extent;
    let t = s.ripple.w + 4.2;
    let drift = t * 0.068;

    let norm_p = p / max(h, vec2<f32>(1.0));
    // Subtle barrel lens curvature for Astral Glass (variant 2).
    if variant == 2 {
        let r2 = dot(norm_p, norm_p);
        p *= (1.0 - 0.06 * r2);
    }

    // 3D pointer parallax driven by Amethyst's live menu light.
    let ptr_norm = clamp(s.light.xy / max(h * 1.4, vec2<f32>(36.0)), vec2<f32>(-1.0), vec2<f32>(1.0));
    let hover_shift = ptr_norm * (hover_amt * 12.0);

    // Unique cosmic slice per button derived from the button's screen center (zero extra attributes).
    let btn_center_uv = s.uv - s.point * s.texel;
    let btn_seed = neb_hash22(floor(btn_center_uv * 29.0 + vec2<f32>(3.1, 7.7)));
    let cloud_offset = btn_seed * 6.5;
    let star_offset = btn_seed * 9.0;

    // Domain-warped gaseous nebula filaments.
    let neb_uv = (p + warp * 0.80 + hover_shift * 0.45) / 108.0 + cloud_offset;
    let q = vec2<f32>(
        neb_fbm(neb_uv + vec2<f32>(drift * 0.78, -drift * 0.45)),
        neb_fbm(neb_uv + vec2<f32>(-drift * 0.55 + 5.2, drift * 0.68 + 1.3)),
    );
    let f = neb_fbm(neb_uv + q * 1.65 + vec2<f32>(drift * 0.32, drift * 0.20));
    let ridge = pow(max(0.001, 1.0 - abs(f * 2.0 - 1.0)), 2.2);

    // Linear-space palettes tuned for deep cosmic depth, crisp star sparkle, and unmistakable variation identity.
    var col_void = vec3<f32>(0.008, 0.003, 0.032);
    var col_mid = vec3<f32>(0.048, 0.012, 0.165);
    var col_hi = vec3<f32>(0.185, 0.048, 0.460);
    var col_glow = vec3<f32>(0.460, 0.145, 0.780);

    if variant == 2 {
        // Astral Glass: sculpted jewel-amethyst + luminous orchid-magenta with icy highlights.
        col_void = vec3<f32>(0.010, 0.004, 0.042);
        col_mid = vec3<f32>(0.088, 0.018, 0.255);
        col_hi = vec3<f32>(0.320, 0.072, 0.620);
        col_glow = vec3<f32>(0.720, 0.220, 0.880);
    } else if variant == 3 {
        // Void Singularity: near-black obsidian cosmos + razor-sharp electric-violet filaments.
        col_void = vec3<f32>(0.002, 0.001, 0.010);
        col_mid = vec3<f32>(0.020, 0.004, 0.092);
        col_hi = vec3<f32>(0.155, 0.028, 0.490);
        col_glow = vec3<f32>(0.480, 0.220, 0.980);
    } else if variant == 4 {
        // Celestial Silk: serene velvety twilight indigo-plum, ultra-calm low-contrast silk.
        col_void = vec3<f32>(0.018, 0.010, 0.056);
        col_mid = vec3<f32>(0.058, 0.026, 0.165);
        col_hi = vec3<f32>(0.135, 0.064, 0.315);
        col_glow = vec3<f32>(0.260, 0.145, 0.500);
    }

    // Secondary buttons use a quiet obsidian-void cosmos so the primary CTA commands attention.
    var bg: vec3<f32>;
    if is_primary {
        bg = mix(col_void, col_mid, smoothstep(0.16, 0.84, f));
        bg = mix(bg, col_hi, smoothstep(0.45, 0.93, f * 0.68 + q.x * 0.52) * select(0.74, 0.92, variant == 2));
        bg += col_glow * ridge * select(select(0.22, 0.34, variant == 3), 0.08, variant == 4);
        let center_glow = exp(-dot(norm_p * vec2<f32>(0.70, 1.05), norm_p * vec2<f32>(0.70, 1.05)) * 1.65);
        bg += col_hi * center_glow * (select(0.11, 0.04, variant == 3) + hover_amt * 0.12);
    } else {
        let sec_void = vec3<f32>(0.007, 0.008, 0.015);
        let sec_mid = vec3<f32>(0.016, 0.016, 0.032);
        let sec_hi = vec3<f32>(0.036, 0.028, 0.072);
        bg = mix(sec_void, sec_mid, smoothstep(0.20, 0.85, f));
        bg = mix(bg, sec_hi, smoothstep(0.55, 0.95, f * 0.7 + q.x * 0.4) * (0.32 + hover_amt * 0.45));
    }

    // Subtle pointer glow pool inside the cosmos.
    let ptr_dist = length(p - s.light.xy) / max(h.x * 0.75, 42.0);
    let ptr_tint = select(vec3<f32>(0.08, 0.09, 0.16), col_glow * 0.22, is_primary);
    bg += ptr_tint * exp(-ptr_dist * ptr_dist * 3.4) * hover_amt;

    // 4-layer analytical parallax starfield (crisp pinpoint stars shining over deep space).
    let star_gain = select(0.22, select(1.05, 1.38, variant == 3), is_primary);
    let spike_gain = select(select(0.85, 1.25, variant == 2 || variant == 3), 0.18, variant == 4);
    let base_uv = p / 84.0 + star_offset;

    let uv1 = base_uv + (warp * 0.45 + hover_shift * 0.20) / 84.0 + vec2<f32>(drift * 0.28, -drift * 0.12);
    var stars = neb_star_layer(uv1, 4.4, t, 1.7, spike_gain * 0.35) * 0.36;

    let uv2 = base_uv + (warp * 0.85 + hover_shift * 0.48) / 84.0 + vec2<f32>(drift * 0.55, -drift * 0.24);
    stars += neb_star_layer(uv2, 2.6, t, 9.3, spike_gain * 0.70) * 0.65;

    let uv3 = base_uv + (warp * 1.35 + hover_shift * 0.90) / 84.0 + vec2<f32>(drift * 0.95, -drift * 0.40);
    stars += neb_star_layer(uv3, 1.5, t, 23.1, spike_gain) * select(0.95, 0.45, variant == 4);

    if variant != 4 {
        let uv4 = base_uv + (warp * 0.62 + hover_shift * 0.30) / 84.0 + vec2<f32>(-drift * 0.35, drift * 0.18);
        stars += neb_star_layer(uv4, 6.2, t * 0.82, 41.9, 0.0) * 0.24;
    }

    var col = bg + stars * star_gain;

    // Caustic light focused along compressed spacetime crests.
    var caustic_tint = vec3<f32>(0.76, 0.52, 1.0);
    if variant == 2 {
        caustic_tint = vec3<f32>(0.54, 0.84, 1.0);
    } else if variant == 3 {
        caustic_tint = vec3<f32>(0.78, 0.48, 1.0);
    } else if variant == 4 {
        caustic_tint = vec3<f32>(0.68, 0.58, 0.92);
    }
    col += caustic_tint * caustic * (0.36 + 0.30 * ridge) * select(0.45, 1.0, is_primary);
    return col;
}

struct NebulaResult {
    color: vec3<f32>,
    emission: vec3<f32>,
    rim_color: vec3<f32>,
    rim_boost: f32,
    border_warp: vec2<f32>,
    wave_energy: f32,
}

fn nebula_evaluate(s: Surface, is_primary: bool, variant: i32) -> NebulaResult {
    let hover_amt = clamp(abs(s.state.x) * 0.75 + s.light.z * 0.45, 0.0, 1.0);
    let st = neb_spacetime(s, is_primary, variant);

    // Chromatic dispersion along the curved spacetime wavefront (3-tap only while rippling/held).
    var disp = 0.16;
    if variant == 2 {
        disp = 0.26;
    } else if variant == 3 {
        disp = 0.22;
    } else if variant == 4 {
        disp = 0.07;
    }

    var cosmos: vec3<f32>;
    if length(st.warp) > 0.25 && disp > 0.01 {
        let c_r = neb_sample_cosmos(s, st.warp * (1.0 + disp), st.caustic, is_primary, variant, hover_amt);
        let c_g = neb_sample_cosmos(s, st.warp,                st.caustic, is_primary, variant, hover_amt);
        let c_b = neb_sample_cosmos(s, st.warp * (1.0 - disp), st.caustic, is_primary, variant, hover_amt);
        cosmos = vec3<f32>(c_r.r, c_g.g, c_b.b);
    } else {
        cosmos = neb_sample_cosmos(s, st.warp, st.caustic, is_primary, variant, hover_amt);
    }

    cosmos *= (1.0 - st.hole_shade);

    // Subtle top glass catchlight (strongest in Astral Glass, gentle in others).
    let norm_p = s.point / max(s.extent, vec2<f32>(1.0));
    let top_gloss = smoothstep(0.35, -1.0, norm_p.y) * smoothstep(1.08, 0.10, abs(norm_p.x));
    let gloss_amt = select(select(0.045, 0.095, variant == 2), 0.03, variant == 4);
    cosmos += vec3<f32>(0.72, 0.62, 1.0) * top_gloss * gloss_amt * select(0.4, 1.0, is_primary);

    // Rim color & energy resonance where the spacetime wave crosses the border.
    let top_rim = smoothstep(0.25, -1.0, norm_p.y);
    let cursor_rim = pow(
        max(0.0, 1.0 - length(s.point - s.light.xy) / max(s.extent.x * 0.72, 48.0)),
        2.0,
    ) * s.light.z;
    var rim_col = select(
        mix(vec3<f32>(0.36, 0.37, 0.48), vec3<f32>(0.76, 0.74, 0.94), top_rim * 0.45 + cursor_rim * 0.65),
        mix(vec3<f32>(0.42, 0.24, 0.84), vec3<f32>(0.82, 0.68, 1.0), top_rim * 0.50 + cursor_rim * 0.65),
        is_primary,
    );
    if variant == 2 && is_primary {
        rim_col = mix(rim_col, vec3<f32>(0.74, 0.88, 1.0), top_rim * 0.42);
    } else if variant == 3 && is_primary {
        rim_col = mix(vec3<f32>(0.32, 0.15, 0.78), vec3<f32>(0.94, 0.84, 1.0), st.wave_energy * 0.85 + cursor_rim * 0.55);
    }
    let rim_boost = select(0.42, 0.82, is_primary) + hover_amt * 0.28 + st.wave_energy * 1.15;

    // HDR emission fed into Vellum's multi-pass optical bloom (kept tight so deep space stays rich).
    let star_pop = max(cosmos - vec3<f32>(0.42), vec3<f32>(0.0));
    let base_emit = select(vec3<f32>(0.0), vec3<f32>(0.11, 0.03, 0.28) * (0.35 + hover_amt * 0.35), is_primary);
    let wave_emit = mix(vec3<f32>(0.42, 0.18, 0.92), vec3<f32>(0.88, 0.74, 1.0), st.caustic)
        * st.wave_energy * select(0.28, 0.78, is_primary);
    let emission = base_emit + star_pop * 0.42 + wave_emit;

    let border_scale = select(0.11, 0.05, variant == 4);
    return NebulaResult(cosmos, emission, rim_col, rim_boost, st.warp * border_scale, st.wave_energy);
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
    let is_primary = surface.shape.z == 1.0;
    let is_secondary = surface.shape.z == 4.0;
    let emphasis = max(surface.state.x, 0.0);
    let raised = max(-surface.state.x, 0.0);
    let focus = surface.state.y;
    let disabled = surface.state.z;
    let compression = surface.state.w;
    let variant = nebula_variant(surface.base.w);
    let pixel = max(fwidth(p.x), 0.001);

    // Nebula custom shader path for active rectangular buttons (keeps circular icon buttons crisp).
    let is_nebula_btn = is_primary || (is_secondary && h.x > h.y * 1.45);
    if variant > 0 && is_nebula_btn && disabled < 0.5 {
        let neb = nebula_evaluate(surface, is_primary, variant);
        let d = distance_to_edge(p - neb.border_warp, h, radius);
        let inside = clamp(0.5 - d / pixel, 0.0, 1.0);
        let rim_width = 1.45 + 0.50 * focus;
        let rim = clamp(0.5 + (d + rim_width) / pixel, 0.0, 1.0);
        let inner_vig = smoothstep(-10.0, 0.0, d);
        var lin = neb.color * mix(1.0, 0.80, inner_vig * select(0.45, 0.78, variant == 2));
        lin = mix(lin, neb.rim_color * neb.rim_boost + lin * 0.35, rim * clamp(neb.rim_boost, 0.0, 1.0));
        let ink = nebula_srgb(lin / (vec3<f32>(1.0) + lin * 0.30));

        let shadow = lifted_shadow(p, h, radius, d, elevation);
        let outer = exp2(-max(d, 0.0) / (4.5 + neb.wave_energy * 6.0))
            * (select(0.10, 0.28, is_primary) + emphasis * 0.16 + neb.wave_energy * 0.42);
        let bloom_col = nebula_srgb(mix(vec3<f32>(0.34, 0.12, 0.78), vec3<f32>(0.76, 0.52, 1.0), neb.wave_energy));
        let opacity = inside + (1.0 - inside) * shadow;
        let fade = 1.0 - smoothstep(12.0, 20.0, d);
        return vec4<f32>(ink * inside + bloom_col * outer * (1.0 - inside), opacity) * surface.shape.w * fade;
    }

    let d = distance_to_edge(p, h, radius);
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
