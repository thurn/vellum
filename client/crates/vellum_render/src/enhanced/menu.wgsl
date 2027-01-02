// Distances are logical points in an orthographic space with +z toward the
// viewer. The same oblique projection places casters and tests receivers.
const fall = vec2<f32>(0.38, 0.92);
const violet = vec3<f32>(0.32, 0.15, 1.0);
const silver = vec3<f32>(0.50, 0.55, 0.72);

struct Bloom {
    direction: vec2<f32>,
    radius: u32,
    strength: f32,
}
@group(0) @binding(0) var<uniform> bloom: Bloom;
@group(0) @binding(1) var blurred: texture_2d<f32>;
@group(0) @binding(2) var linear_sampler: sampler;
@group(1) @binding(1) var depth_map: texture_depth_2d;
@group(1) @binding(2) var key_sampler: sampler_comparison;

fn depth(z: f32) -> f32 {
    return (32.0 - z) / 48.0;
}

@vertex
fn project(face: Face, @builtin(vertex_index) i: u32) -> Surface {
    let z = face.shape.y + face.light.w;
    var s = quad(face, i, fall * z);
    s.position.z = depth(z);
    return s;
}

fn edge(s: Surface) -> f32 {
    return distance_to_edge(s.point, s.extent, min(s.shape.x, min(s.extent.x, s.extent.y)));
}

@fragment
fn cast_shadow(s: Surface) {
    if edge(s) > 0.0 || s.shape.w < 0.5 {
        discard;
    }
}

// Compare with the blocker in front of this receiver. The separation of
// their planes sets the penumbra of the area key. A small depth bias keeps
// a flat surface from darkening itself.
fn visibility(s: Surface, z: f32, grain: f32) -> f32 {
    // Bare faces float over the table with no panel beneath them and skip the shadow map.
    if nebula_is_bare(s.base.w) {
        return 1.0;
    }
    let uv = s.uv + fall * z * s.texel;
    let size = vec2<i32>(textureDimensions(depth_map));
    let pixel = clamp(vec2<i32>(uv * vec2<f32>(size)), vec2<i32>(0), size - 1);
    // Include the upstream blocker when estimating the radius so the
    // penumbra does not stop abruptly at the middle of the shadow.
    let upstream = clamp(pixel - vec2<i32>(fall * s.texel * vec2<f32>(size) * 4.0),
        vec2<i32>(0), size - 1);
    let nearest = min(textureLoad(depth_map, pixel, 0), textureLoad(depth_map, upstream, 0));
    let separation = (depth(z) - nearest) * 48.0;
    if separation <= 0.1 {
        return 1.0;
    }
    let step = s.texel * clamp(0.74 * separation, 1.0, 5.0);
    let angle = grain * 6.283185;
    var tap = vec2<f32>(cos(angle), sin(angle));
    var light = 0.0;
    for (var i = 0; i < 12; i++) {
        light += textureSampleCompareLevel(depth_map, key_sampler,
            uv + step * tap * sqrt((f32(i) + 0.5) / 12.0), depth(z + 0.12));
        tap = mat2x2<f32>(-0.73737, 0.67549, -0.67549, -0.73737) * tap;
    }
    return light / 12.0;
}

fn light_vector(s: Surface) -> vec3<f32> {
    return vec3<f32>(s.light.xy - s.point, 35.0 - s.shape.y - s.light.w);
}

// The violet emphasis of a lit primary button or field, and the neutral rise of any other lit
// button: `instance` in `menu.rs` writes 1 and -1.
fn emphasis(s: Surface) -> f32 {
    return max(s.state.x, 0.0);
}

fn raised(s: Surface) -> f32 {
    return max(-s.state.x, 0.0);
}

// How much of the pointer's light a surface takes. A panel or popup takes all of it, and a
// control only while it is lit, so hovering one button never tints the button beside it.
fn reached(s: Surface) -> f32 {
    return select(1.0, s.state.x * s.state.x, s.shape.z == 1.0 || s.shape.z == 4.0 || s.shape.z == 2.0);
}

// The hue of the pointer's light on `s`: silver on a lit button that is not the primary.
fn tone(s: Surface) -> vec3<f32> {
    return mix(violet, silver, raised(s));
}

fn contact(s: Surface) -> f32 {
    let v = light_vector(s);
    return (1.0 - s.state.z) * s.light.z * 1400.0 / (600.0 + dot(v, v)) * reached(s);
}

// The rim catches the local light near the pointer, its only highlight. It
// stays soft, so a hovered control shows no white hot spot on its rim.
fn catches(s: Surface, d: f32) -> f32 {
    let local = spot(s.point - s.light.xy, vec2<f32>(21.0)) * s.light.z * reached(s);
    return 0.45 * local * exp2(-abs(d) / 2.7);
}

// Emit only the bright line in linear light. Opaque interiors erase any
// covered emission, even when the popup has no light of its own.
@fragment
fn emit(s: Surface) -> @location(0) vec4<f32> {
    let variant = nebula_variant(s.base.w);
    let is_primary = s.shape.z == 1.0;
    let is_secondary = s.shape.z == 4.0;
    let pixel = max(fwidth(s.point.x), 0.001);

    let is_nebula_btn = is_primary || (is_secondary && s.extent.x > s.extent.y * 1.45);
    if variant > 0 && is_nebula_btn && s.state.z < 0.5 {
        let neb = nebula_evaluate(s, is_primary, variant);
        let radius = min(s.shape.x, min(s.extent.x, s.extent.y));
        let d = distance_to_edge(s.point - neb.border_warp, s.extent, radius);
        let cover = clamp(0.5 - d / pixel, 0.0, 1.0);
        let rim = clamp(0.5 + (d + 2.5) / pixel, 0.0, 1.0);
        let rim_light = neb.rim_color * (select(0.08, 0.36, is_primary) + emphasis(s) * 0.25 + neb.wave_energy * 0.95) * rim;
        let light = neb.emission * 0.65 + rim_light + vec3<f32>(0.84, 0.78, 1.0) * catches(s, d);
        return vec4<f32>(light, 1.0) * cover * s.shape.w;
    }

    let d = edge(s);
    let cover = clamp(0.5 - d / pixel, 0.0, 1.0);
    let rim = clamp(0.5 + (d + 2.4 - 0.9 * s.state.w) / pixel, 0.0, 1.0);
    let power = emphasis(s) * (0.40 - 0.26 * s.state.w);
    let light = (violet * power + tone(s) * contact(s) * 0.30) * rim
        + vec3<f32>(0.82, 0.80, 1.0) * catches(s, d);
    return vec4<f32>(light, 1.0) * cover * s.shape.w;
}

// The signed distance gradient turns the normal continuously around corners.
fn normal(s: Surface, d: f32) -> vec3<f32> {
    let q = abs(s.point) - s.extent + min(s.shape.x, min(s.extent.x, s.extent.y));
    let outward = max(q, vec2<f32>(0.0));
    let axis = select(vec2<f32>(0, 1), vec2<f32>(1, 0), q.x > q.y);
    let direction = select(axis, outward / max(length(outward), 0.001), max(q.x, q.y) > 0.0);
    let slope = smoothstep(-3.2, 0.0, d) * 0.9;
    return normalize(vec3<f32>(sign(s.point) * direction * slope, 1.0));
}

fn reflectance(n: vec3<f32>, light: vec3<f32>, power: f32) -> f32 {
    let half_vector = normalize(light + vec3<f32>(0, 0, 1));
    return pow(max(0.0, dot(n, half_vector)), power);
}

fn srgb(linear: vec3<f32>) -> vec3<f32> {
    let c = max(linear, vec3<f32>(0));
    return select(1.055 * pow(c, vec3<f32>(1.0 / 2.4)) - 0.055, 12.92 * c, c < vec3<f32>(0.0031308));
}

@fragment
fn shade(s: Surface) -> @location(0) vec4<f32> {
    let variant = nebula_variant(s.base.w);
    let is_primary = s.shape.z == 1.0;
    let is_secondary = s.shape.z == 4.0;
    let pixel = max(fwidth(s.point.x), 0.001);
    let grain = fract(52.982 * fract(dot(s.position.xy, vec2<f32>(0.06711, 0.00584))));
    let radius = min(s.shape.x, min(s.extent.x, s.extent.y));

    let is_nebula_btn = is_primary || (is_secondary && s.extent.x > s.extent.y * 1.45);
    if variant > 0 && is_nebula_btn && s.state.z < 0.5 {
        let neb = nebula_evaluate(s, is_primary, variant);
        let d = distance_to_edge(s.point - neb.border_warp, s.extent, radius);
        let inside = clamp(0.5 - d / pixel, 0.0, 1.0);
        let rim_width = 1.55 + 0.50 * s.state.y;
        let rim = clamp(0.5 + (d + rim_width) / pixel, 0.0, 1.0);
        let n = normal(s, d);
        let key = normalize(vec3<f32>(-fall, 1.0));
        let diffuse = max(0.0, dot(n, key));
        let local = contact(s);
        let local_spec = reflectance(n, normalize(light_vector(s)), 35.0);

        let inner_vig = smoothstep(-11.0, 0.0, d);
        var ink = neb.color * mix(1.0, 0.78, inner_vig * select(0.45, 0.82, variant == 2));
        let rim_spec = vec3<f32>(0.88, 0.84, 1.0) * local * (0.18 + 1.35 * local_spec);
        let rim_lit = neb.rim_color * (0.65 + 0.45 * diffuse) * neb.rim_boost + rim_spec;
        ink = mix(ink, rim_lit + ink * 0.25, rim * clamp(neb.rim_boost, 0.0, 1.0));

        // Real multi-pass GPU bloom sampled from the `emit` pass, hugging the button rim cleanly.
        let spread = textureSampleLevel(blurred, linear_sampler, s.uv, 0.0).rgb * bloom.strength;
        let spark = catches(s, d);
        let rim_falloff = exp2(-max(d, 0.0) / 4.2);
        let reach = clamp(2.6 + 0.50 * s.shape.y + neb.wave_energy * 2.4, 2.2, 6.2);
        let tight_halo = mix(violet, vec3<f32>(0.76, 0.52, 1.0), neb.wave_energy)
            * (select(0.015, 0.11, is_primary) + emphasis(s) * 0.07 + neb.wave_energy * 0.28 * rim_falloff)
            * exp2(-abs(d) / reach);
        let bloom_gain = select(0.38, 0.85, is_primary) + neb.wave_energy * 0.45 * rim_falloff;
        let glow = tight_halo + spread * bloom_gain + vec3<f32>(spark * 0.64);
        let lit_in = ink + glow * 0.22;
        let tone_mapped = lit_in / (vec3<f32>(1.0) + lit_in * 0.18);
        let color = srgb(tone_mapped) + 0.008 * (grain - 0.5);

        let contact_shadow = select(
            0.34 * exp2(-max(0.0, d) / 2.4),
            lifted_shadow(s.point, s.extent, radius, d, s.shape.y),
            nebula_is_bare(s.base.w),
        );
        let fade = 1.0 - smoothstep(10.0, 20.0, d);
        let spill = srgb(glow) * 0.72;
        return mix(vec4<f32>(spill, min(0.74, contact_shadow)), vec4<f32>(color, 1.0), inside) * s.shape.w * fade;
    }

    let d = edge(s);
    let inside = clamp(0.5 - d / pixel, 0.0, 1.0);
    let panel = s.shape.z == 0.0;
    let field = s.shape.z == 2.0;
    let rim_width = select(1.45, 2.35, panel) + 0.55 * s.state.y - 0.50 * s.state.w;
    let rim = clamp(0.5 + (d + rim_width) / pixel, 0.0, 1.0);
    let n = normal(s, d);
    let key = normalize(vec3<f32>(-fall, 1));
    let z = s.shape.y + s.light.w;
    // The bevel and the floor share one shadow lookup. Outside the
    // panel only the floor receives the shadow.
    let floor = panel && inside < 0.5;
    let light = visibility(s, select(z, -8.0, floor), grain);
    let local = contact(s);
    let uv = 0.5 * (s.point / s.extent + 1.0);
    // The broad key shades the bevel by its slope but casts no highlight of
    // its own: the pointer's light and a press's ripple are the only ones.
    let diffuse = max(0.0, dot(n, key));
    let local_spec = reflectance(n, normalize(light_vector(s)), 35.0);
    let base = pow((s.base.rgb + 0.055) / 1.055, vec3<f32>(2.4));
    let emph = emphasis(s);
    let shade = select(0.90 - 0.48 * uv.y, 1.0 - 0.16 * uv.y, panel);
    var ink = base * (1.0 - 0.26 * emph) * (shade - select(0.0, 0.21, field)) * (0.48 + 0.77 * diffuse);
    ink += silver * 0.024 * exp2(-abs(d + 2.0) / 3.4);
    // A soft pool of the pointer's light on a control's face, not only its
    // rim. A panel or popup behind the controls takes no pool.
    let control = select(0.0, 1.0, s.shape.z == 1.0 || s.shape.z == 4.0 || field);
    let pool = s.light.z * spot(s.point - s.light.xy, vec2<f32>(80.0)) * (1.0 - s.state.z)
        * control;
    let lift = raised(s);
    ink += tone(s) * local * (0.039 + 0.032 * local_spec)
        + mix(vec3<f32>(0.08, 0.05, 0.21), vec3<f32>(0.06, 0.07, 0.10), lift) * pool * reached(s);
    ink += mix(vec3<f32>(0.16, 0.10, 0.42), vec3<f32>(0.14, 0.15, 0.20), lift) * ripple(s)
        * control;
    // As the face sinks below its resting height it loses the broad key.
    // Leave the bevel and the reflection at the contact point legible.
    ink *= 1.0 - 0.64 * s.state.w;
    let bevel = silver * (0.40 + 0.40 * diffuse + 0.20 * uv.y) * (1.0 + 0.25 * lift);
    let highlight = vec3<f32>(0.84, 0.81, 1.0) * local * (0.21 + 1.6 * local_spec);
    ink = mix(ink, mix(bevel, vec3<f32>(0.62, 0.49, 1.0), 0.7 * emph) + highlight, rim);
    let inset = select(0.0, 1.0 - smoothstep(0.15, 1.05, abs(d + 7.0)), panel);
    ink = mix(ink, silver, inset * 0.10);
    ink *= (0.26 + 0.74 * light) * (1.0 - 0.61 * s.state.z);

    // Filtered light stays with its emitter so a covered row cannot shine
    // through an opaque popup. The tight part survives a zero bloom strength.
    let spread = textureSampleLevel(blurred, linear_sampler, s.uv, 0.0).rgb * bloom.strength;
    let reach = clamp(2.0 + 0.55 * s.shape.y - 1.3 * s.state.w, 1.6, 5.8);
    let spark = catches(s, d);
    let glow = (violet * 0.09 * emph + tone(s) * 0.04 * local) * exp2(-abs(d) / reach)
        + spread * min(1.0, emph + local + spark) + vec3<f32>(spark * 0.64);
    let color = srgb(ink + glow) + 0.011 * (grain - 0.5);
    let floor_shadow = select(0.0, 0.30 * (1.0 - light), floor);
    // A bare face floats over the table with no panel to receive its shadow in the map, so it
    // draws the Baseline shader's analytic shadow, which widens with its elevation.
    let contact_shadow = select(0.32 * exp2(-max(0.0, d) / select(2.2, 14.0, panel)),
        lifted_shadow(s.point, s.extent, radius, d, s.shape.y), nebula_is_bare(s.base.w));
    let shadow = min(0.74, floor_shadow + contact_shadow);
    let fade = 1.0 - smoothstep(10.0, select(20.0, 45.0, panel), d);
    let spill = srgb(glow) * 0.57;
    return mix(vec4<f32>(spill, shadow), vec4<f32>(color, 1.0), inside) * s.shape.w * fade;
}
