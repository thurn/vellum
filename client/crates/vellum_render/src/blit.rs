//! A sampled color target cached at its raster size and drawn with a single triangle.

use kit_base::geometry::Rect;

use crate::count::{self, FragmentCounter};
use crate::screen;

pub(crate) struct Blit {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    target: Option<Sampled>,
    label: &'static str,
}

struct Sampled {
    view: wgpu::TextureView,
    binding: wgpu::BindGroup,
    size: [u32; 2],
}

impl Blit {
    pub(crate) fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        label: &'static str,
    ) -> Self {
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some(label),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some(label),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        // This triangle also fills the viewport when the renderer composites an inset.
        let shader = screen::shader(device, label, include_str!("blit.wgsl"));
        let pipeline = screen::pipeline(
            device,
            label,
            &shader,
            Some(&pipeline_layout),
            "blit",
            format,
            None,
        );
        Self {
            pipeline,
            layout,
            target: None,
            label,
        }
    }

    pub(crate) fn discard_target(&mut self) {
        self.target = None;
    }

    pub(crate) fn bind_group_layout(&self) -> &wgpu::BindGroupLayout {
        &self.layout
    }

    pub(crate) fn binding(&self) -> &wgpu::BindGroup {
        &self
            .target
            .as_ref()
            .expect("the blit source was drawn")
            .binding
    }

    pub(crate) fn target(
        &mut self,
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        size: [u32; 2],
        sampler: &wgpu::Sampler,
    ) -> wgpu::TextureView {
        if let Some(target) = &self.target
            && target.size == size
        {
            return target.view.clone();
        }
        let texture = crate::target::texture(
            device,
            format,
            size,
            self.label,
            wgpu::TextureUsages::TEXTURE_BINDING,
        );
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let binding = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some(self.label),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
            ],
        });
        self.target = Some(Sampled {
            view: view.clone(),
            binding,
            size,
        });
        view
    }

    pub(crate) fn paint(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        output: &wgpu::TextureView,
        viewport: Option<Rect>,
        counter: Option<&FragmentCounter>,
    ) {
        let load = if viewport.is_some() {
            wgpu::LoadOp::Load
        } else {
            wgpu::LoadOp::Clear(wgpu::Color::BLACK)
        };
        let mut pass = screen::pass(encoder, self.label, output, load, None);
        if let Some(rect) = viewport {
            pass.set_viewport(rect.x, rect.y, rect.width, rect.height, 0.0, 1.0);
        }
        count::begin(counter, &mut pass);
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(
            0,
            &self
                .target
                .as_ref()
                .expect("the blit source was drawn")
                .binding,
            &[],
        );
        pass.draw(0..3, 0..1);
        count::end(counter, &mut pass);
    }
}
