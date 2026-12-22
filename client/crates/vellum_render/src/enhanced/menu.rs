//! The tabletop is resolved before the menu takes over its depth map and
//! blur passes. The menu keeps the filtered light while its faces are unchanged.

use wgpu::util::DeviceExt;

use super::Enhanced;
use crate::count::{self, FragmentCounter};
use crate::draw::Draws;
use crate::menu::{Menu, Pass, pipeline};

pub(super) struct Passes {
    cast: wgpu::RenderPipeline,
    emit: wgpu::RenderPipeline,
    shade: wgpu::RenderPipeline,
    empty_bloom: wgpu::BindGroup,
}

impl Passes {
    fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        lit: &wgpu::BindGroupLayout,
    ) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Amethyst lighting"),
            source: wgpu::ShaderSource::Wgsl(
                concat!(include_str!("../menu.wgsl"), include_str!("menu.wgsl")).into(),
            ),
        });
        let bloom_layout = super::bloom::layout(device);
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("menu bloom and key"),
            bind_group_layouts: &[Some(&bloom_layout), Some(lit)],
            immediate_size: 0,
        });
        let black = device
            .create_texture(&wgpu::TextureDescriptor {
                label: Some("empty menu bloom"),
                size: wgpu::Extent3d {
                    width: 1,
                    height: 1,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
            .create_view(&wgpu::TextureViewDescriptor::default());
        let uniforms = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("empty menu bloom"),
            contents: bytemuck::bytes_of(&<super::bloom::Uniforms as bytemuck::Zeroable>::zeroed()),
            usage: wgpu::BufferUsages::UNIFORM,
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("empty menu bloom"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let empty_bloom = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("empty menu bloom"),
            layout: &bloom_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniforms.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&black),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
            ],
        });
        Self {
            cast: pipeline(device, &shader, format, None, Pass::Shadow),
            emit: pipeline(device, &shader, format, None, Pass::Emission),
            shade: pipeline(device, &shader, format, Some(&layout), Pass::Lit),
            empty_bloom,
        }
    }

    fn shadows(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        menu: &Menu,
        map: &wgpu::TextureView,
        counter: Option<&FragmentCounter>,
        timestamp_writes: Option<wgpu::RenderPassTimestampWrites<'_>>,
    ) {
        let mut depth = super::depth_attachment(map);
        depth.depth_ops.as_mut().expect("depth attachment").store = wgpu::StoreOp::Store;
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("menu shadow map"),
            color_attachments: &[],
            depth_stencil_attachment: Some(depth),
            timestamp_writes,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        count::begin(counter, &mut pass);
        menu.stack(&mut pass, &self.cast);
        count::end(counter, &mut pass);
    }
}

/// A face reads the filtered emission and the key's depth map. Foreground
/// records immediately switch back to their own pipelines and bindings.
#[derive(Clone, Copy)]
pub(crate) struct Lighting<'a> {
    shade: &'a wgpu::RenderPipeline,
    bloom: &'a wgpu::BindGroup,
    key: &'a wgpu::BindGroup,
    pub(crate) vfx: &'a wgpu::RenderPipeline,
}

impl Lighting<'_> {
    pub(crate) fn bind(self, pass: &mut wgpu::RenderPass<'_>) {
        pass.set_pipeline(self.shade);
        pass.set_bind_group(0, self.bloom, &[]);
        pass.set_bind_group(1, self.key, &[]);
    }
}

/// A flat layer borrows the resources prepared for its frame. Both sides of a backdrop
/// share that lighting. Drawing a new frame over a held one requires a fresh preparation.
#[derive(Clone, Copy)]
pub(crate) enum FlatLayer<'a> {
    Plain(&'a wgpu::RenderPipeline),
    Menu(Lighting<'a>),
}

impl<'a> FlatLayer<'a> {
    pub(crate) fn lighting(self) -> Option<Lighting<'a>> {
        match self {
            Self::Plain(_) => None,
            Self::Menu(lighting) => Some(lighting),
        }
    }
}

impl Enhanced {
    /// Cast the faces into the shadow map and filter their emission before handing out the
    /// bindings that sample them. Return the draw count even if the slot has no bind group.
    pub(crate) fn prepare_menu(
        &mut self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        draws: &Draws,
        counter: Option<&FragmentCounter>,
    ) -> (u32, FlatLayer<'_>) {
        let vfx = self.vfx.layer();
        let Some(menu) = draws.menu else {
            return (0, FlatLayer::Plain(vfx));
        };
        let passes = self
            .menu
            .get_or_insert_with(|| Passes::new(device, self.format, &self.layout));
        let mut draw_calls = 0;
        if menu.has_shadow_casters() {
            // Metal can finish filtering emission before it starts drawing the shadow map.
            self.shadow.invalidate();
            passes.shadows(
                encoder,
                menu,
                &self.shadow.view,
                counter,
                draws.timestamps(crate::GpuPass::Menu),
            );
            draw_calls += 1;
        }
        let bloom = if menu.has_emission() {
            draw_calls += self.bloom.menu(encoder, menu, &passes.emit, counter, draws);
            self.bloom.menu_light()
        } else {
            &passes.empty_bloom
        };
        let Some(key) = self.groups.get(draws.slot.index) else {
            return (draw_calls, FlatLayer::Plain(vfx));
        };
        let lighting = Lighting {
            shade: &passes.shade,
            bloom,
            key,
            vfx,
        };
        (draw_calls, FlatLayer::Menu(lighting))
    }
}
