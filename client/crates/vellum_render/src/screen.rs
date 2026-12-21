//! Full-screen passes: a fragment shader run once for every pixel of a target, drawn as one
//! triangle that covers it with no vertex buffer. Bloom, the backdrop filters and the blit of a
//! cached picture are all such passes, and share the vertex stage in `screen.wgsl`, the pipeline
//! that draws it and the render pass it is drawn in.

/// A full-screen pass's shader: the shared vertex stage `vs_screen`, its output `ScreenOut`
/// and the sRGB helpers, followed by the `fragment` source with the pass's own entry points.
pub(crate) fn shader(device: &wgpu::Device, label: &str, fragment: &str) -> wgpu::ShaderModule {
    device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some(label),
        source: wgpu::ShaderSource::Wgsl([include_str!("screen.wgsl"), fragment].concat().into()),
    })
}

/// A pipeline named `label` that runs the `fragment` entry point of `shader` (made by
/// `shader`) over the whole target, with bind groups laid out as `layout` (derived from the
/// shader when `None`), into a target of `format`. With `blend`, it blends into the target's
/// color and leaves its alpha alone; without, it replaces every channel.
pub(crate) fn pipeline(
    device: &wgpu::Device,
    label: &str,
    shader: &wgpu::ShaderModule,
    layout: Option<&wgpu::PipelineLayout>,
    fragment: &str,
    format: wgpu::TextureFormat,
    blend: Option<wgpu::BlendState>,
) -> wgpu::RenderPipeline {
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(label),
        layout,
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some("vs_screen"),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            buffers: &[],
        },
        fragment: Some(wgpu::FragmentState {
            module: shader,
            entry_point: Some(fragment),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format,
                blend,
                write_mask: if blend.is_some() {
                    wgpu::ColorWrites::COLOR
                } else {
                    wgpu::ColorWrites::ALL
                },
            })],
        }),
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        multiview_mask: None,
        cache: None,
    })
}

/// A render pass named `label` into `view` with no depth buffer, which first does `load` to
/// the view's pixels.
pub(crate) fn pass<'e>(
    encoder: &'e mut wgpu::CommandEncoder,
    label: &str,
    view: &wgpu::TextureView,
    load: wgpu::LoadOp<wgpu::Color>,
    timestamp_writes: Option<wgpu::RenderPassTimestampWrites<'_>>,
) -> wgpu::RenderPass<'e> {
    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some(label),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
                load,
                store: wgpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: None,
        timestamp_writes,
        occlusion_query_set: None,
        multiview_mask: None,
    })
}

/// Clears a target to transparent black before a pass draws into it.
pub(crate) const CLEAR: wgpu::LoadOp<wgpu::Color> = wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT);
