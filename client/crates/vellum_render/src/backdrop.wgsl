// The full-screen backdrop filter (backdrop.rs): downsamples into a smaller sRGB target,
// reuses bloom's precomputed separable Gaussian blur, then composites back at full resolution
// with the color filters. When there is no blur, `composite` reads the source directly.

struct Backdrop {
    // x: 1 when `composite` reads linear values directly (zero-blur path) and must encode sRGB.
    // y: 1 when the output is linear and `composite` must decode sRGB back to linear.
    // z: 1 when `downsample` reads linear values and must encode sRGB before blurring.
    flags: vec4<f32>,
    // The color filters' matrix, one row of weights of red, green and blue to a vector.
    rows: array<vec4<f32>, 3>,
}

@group(0) @binding(0) var source: texture_2d<f32>;
@group(0) @binding(1) var linear_sampler: sampler;
@group(0) @binding(2) var<uniform> backdrop: Backdrop;

@fragment
fn downsample(in: ScreenOut) -> @location(0) vec4<f32> {
    var color = textureSampleLevel(source, linear_sampler, in.uv, 0.0).rgb;
    if backdrop.flags.z != 0.0 {
        color = encode_srgb(color);
    }
    return vec4<f32>(color, 1.0);
}

@fragment
fn composite(in: ScreenOut) -> @location(0) vec4<f32> {
    var color = textureSampleLevel(source, linear_sampler, in.uv, 0.0).rgb;
    if backdrop.flags.x != 0.0 {
        color = encode_srgb(color);
    }
    color = clamp(
        vec3<f32>(
            dot(backdrop.rows[0].xyz, color),
            dot(backdrop.rows[1].xyz, color),
            dot(backdrop.rows[2].xyz, color),
        ),
        vec3<f32>(0.0),
        vec3<f32>(1.0),
    );
    if backdrop.flags.y != 0.0 {
        color = decode_srgb(color);
    }
    return vec4<f32>(color, 1.0);
}
