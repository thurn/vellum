//! The clockwork tabletop. One immutable mesh is seen from both the camera and
//! the key light. Its surface is flush with the old floor, including on phones.
mod model;
mod motion;

use kit_frame::frame::{Band, Frame, Material, sprites};
use wgpu::util::DeviceExt;

use super::{DEPTH, Enhanced, SAMPLES, SHADER, shadow};
use crate::slots::Slots;

pub(crate) fn floor(frame: &Frame) -> Option<f32> {
    frame
        .draws
        .iter()
        .take(frame.opaque as usize)
        .find(|draw| draw.is_tabletop())
        .map(|draw| draw.model[11])
}

// The leaves and gears use one coordinate system across all window sizes.
pub(super) fn placement(frame: &Frame, floor: Option<f32>, darkness: f32) -> [f32; 4] {
    let Some(z) = floor else {
        return [darkness, 0., 0., 0.];
    };
    let m = frame.view_projection;
    let width = (m.w_axis.w / m.x_axis.x).abs();
    let height = (m.w_axis.w / m.y_axis.y).abs();
    [darkness, width / 515., height, z]
}

// The glass reflects the underside and luminous edge of the held card.
// Only its pose is needed. A preview or tray has no physical position here.
pub(super) fn mirror(frame: &Frame) -> [[f32; 4]; 3] {
    let start = frame.bands[Band::Dragged as usize] as usize;
    let end = frame.bands[Band::Foreground as usize] as usize;
    let Some(draw) = frame.draws[start..end]
        .iter()
        .find(|d| d.material == Material::Card as u8 && !d.is_edge_only() && d.tint[3] > 127)
    else {
        return [[0.; 4]; 3];
    };
    let m = draw.model;
    let axis = |i: usize, width: f32| {
        let v = glam::Vec3::new(m[i], m[i + 4], m[i + 8]);
        (v / (width * v.length_squared()).max(0.0001))
            .extend(width * v.length())
            .to_array()
    };
    [
        [m[3], m[7], m[11], f32::from(draw.tint[3]) / 255.],
        axis(0, frame.card.x),
        axis(1, frame.card.y),
    ]
}

// Only the brightest burst or orb lights the scenery. The source follows
// the sprite in world space and fades with it, even on a paused replay.
pub(super) fn flash(frame: &Frame) -> [[f32; 4]; 2] {
    let start = frame.bands[Band::Glows as usize] as usize;
    let end = frame.bands[Band::Particles as usize] as usize;
    let mut result = [[0.0; 4]; 2];
    for draw in &frame.draws[start..end] {
        if draw.material != Material::Glow as u8
            || draw.layer != sprites::PAGE
            || (draw.uv != sprites::BURST.rect && draw.uv != sprites::DISC.rect)
        {
            continue;
        }
        let [r, g, b, alpha] = draw.tint.map(|x| f32::from(x) / 255.0);
        let intensity = alpha * (1.0 - draw.params[0]) * r.max(g).max(b);
        if intensity > result[0][3] {
            let m = draw.model;
            result = [[m[3], m[7], m[11], intensity], [r * r, g * g, b * b, 0.0]];
        }
    }
    result
}

pub(crate) struct Scene {
    motion: motion::Motion,
    vertices: wgpu::Buffer,
    count: u32,
    surface: wgpu::RenderPipeline,
    lighting: Lighting,
    crystal: wgpu::RenderPipeline,
}

fn mesh(device: &wgpu::Device) -> (wgpu::Buffer, u32) {
    let mesh = model::instruments();
    let vertices = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("observatory"),
        contents: bytemuck::cast_slice(&mesh),
        usage: wgpu::BufferUsages::VERTEX,
    });
    (vertices, mesh.len() as u32)
}

enum Lighting {
    Baseline(Vec<wgpu::BindGroup>),
    Enhanced(wgpu::RenderPipeline),
}

impl Scene {
    pub(crate) fn enhanced(&self) -> bool {
        matches!(self.lighting, Lighting::Enhanced(_))
    }

    pub(crate) fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        frame: &wgpu::BindGroupLayout,
        slots: &Slots,
        tier: Option<&Enhanced>,
    ) -> Self {
        let (vertices, count) = mesh(device);
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("observatory"),
            source: wgpu::ShaderSource::Wgsl(
                [SHADER, include_str!("observatory.wgsl")].concat().into(),
            ),
        });
        let (layout, groups) = match tier {
            Some(tier) => (tier.shadow.pipeline.get_bind_group_layout(1), Vec::new()),
            None => shadow::uniform_groups(device, &slots.uniforms().collect::<Vec<_>>()),
        };
        let light = tier.map_or(&layout, |tier| &tier.layout);
        let surface = if tier.is_some() {
            "instrument_fragment"
        } else {
            "instrument_baseline"
        };
        let pipeline = |caster: bool, glass: bool| {
            let label = Some(if caster {
                "instrument shadows"
            } else {
                "observatory"
            });
            let groups = if caster {
                [None, Some(&layout)]
            } else {
                [Some(frame), Some(light)]
            };
            let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label,
                bind_group_layouts: &groups,
                immediate_size: 0,
            });
            let targets = [Some(wgpu::ColorTargetState {
                format,
                blend: glass.then_some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                write_mask: wgpu::ColorWrites::ALL,
            })];
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label,
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some(if caster { "instrument_shadow" } else { "instrument_vertex" }),
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: size_of::<model::Vertex>() as u64,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x2, 3 => Float32x4],
                    })],
                },
                fragment: (!caster).then_some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some(if glass { "crystal_fragment" } else { surface }),
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                    targets: &targets,
                }),
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: DEPTH,
                    depth_write_enabled: Some(true),
                    depth_compare: Some(wgpu::CompareFunction::Less),
                    stencil: wgpu::StencilState::default(),
                    bias: if let Some(tier) = tier.filter(|_| caster) {
                        let map = &tier.tuning.enhanced.shadow_map;
                        wgpu::DepthBiasState {
                            constant: map.bias,
                            slope_scale: map.slope_bias,
                            clamp: 0.0,
                        }
                    } else {
                        wgpu::DepthBiasState::default()
                    },
                }),
                multisample: wgpu::MultisampleState {
                    count: if caster || tier.is_none() { 1 } else { SAMPLES },
                    ..Default::default()
                },
                multiview_mask: None,
                cache: None,
            })
        };
        Self {
            motion: motion::Motion::default(),
            vertices,
            count,
            surface: pipeline(false, false),
            lighting: if tier.is_some() {
                Lighting::Enhanced(pipeline(true, false))
            } else {
                Lighting::Baseline(groups)
            },
            crystal: pipeline(false, true),
        }
    }

    pub(super) fn cast(&self, pass: &mut wgpu::RenderPass<'_>) {
        let Lighting::Enhanced(caster) = &self.lighting else {
            unreachable!("only Enhanced draws a shadow map");
        };
        pass.set_pipeline(caster);
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.draw(6..self.count, 0..1);
    }

    pub(crate) fn draw(&self, pass: &mut wgpu::RenderPass<'_>, slot: usize) {
        if let Lighting::Baseline(groups) = &self.lighting {
            pass.set_bind_group(1, &groups[slot], &[]);
        }
        pass.set_pipeline(&self.surface);
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.draw(6..self.count, 0..1);
        // The glass transmits light and closes the depth buffer at the table plane.
        pass.set_pipeline(&self.crystal);
        pass.draw(0..6, 0..1);
    }
}
