// Copies a scaled scene into the display target and adds the blurred bloom light in one pass.
struct Bloom {
    direction: vec2<f32>,
    radius: u32,
    strength: f32,
    weights: array<vec4<f32>, 4>,
};

@group(0) @binding(0) var picture: texture_2d<f32>;
@group(0) @binding(1) var filtered: sampler;
@group(1) @binding(0) var<uniform> b: Bloom;
@group(1) @binding(1) var bloom: texture_2d<f32>;
@group(1) @binding(2) var bloom_sampler: sampler;

@fragment
fn upscale_bloom(in: ScreenOut) -> @location(0) vec4f {
    let scene = textureSample(picture, filtered, in.uv);
    let light = textureSampleLevel(bloom, bloom_sampler, in.uv, 0.0);
    return vec4f(scene.rgb + light.rgb * b.strength, scene.a);
}
