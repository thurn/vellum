// Copies a scene into the viewport using linear filtering.
@group(0) @binding(0) var picture: texture_2d<f32>;
@group(0) @binding(1) var filtered: sampler;

@fragment
fn blit(in: ScreenOut) -> @location(0) vec4f {
    return textureSample(picture, filtered, in.uv);
}
