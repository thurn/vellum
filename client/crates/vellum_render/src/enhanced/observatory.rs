//! Optional Enhanced tabletop. One immutable mesh is seen from both the camera and
//! the key light. Its surface is flush with the old floor, including on phones.
mod model;

use kit_base::data::lighting::ShadowMap;
use kit_frame::frame::{Band, Frame, Material, sprites};
use wgpu::util::DeviceExt;

use super::{DEPTH, SAMPLES, SHADER, Shadow};

// Solid table records also draw small shapes. Only a cloth or a painted floor
// has a nonzero third parameter (Draw::tabletop and Draw::tabletop_image).
pub(super) fn floor(frame: &Frame) -> Option<f32> {
    frame
        .draws
        .iter()
        .take(frame.opaque as usize)
        .find(|draw| draw.material == Material::Table as u8 && draw.params[2] != 0.0)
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

// Project each card onto the deck along the viewing rays. An elevated
// stack card and a tapped permanent can both reach beyond their centres.
// The inverse projection gives the eye (or a direction for an overhead
// orthographic view) in homogeneous coordinates.
pub(super) fn travel(frame: &Frame, scale: f32, floor: f32) -> [f32; 4] {
    use glam::{Vec4, Vec4Swizzles, vec3};
    let eye = frame.view_projection.inverse() * Vec4::Z;
    let mut reach = [0.0_f32; 2];
    let dragged = frame.bands[Band::Dragged as usize] as usize;
    let end = frame.bands[Band::Foreground as usize] as usize;
    for card in frame.draws[..frame.layer as usize]
        .iter()
        .chain(&frame.draws[dragged..end])
    {
        if card.material != Material::Card as u8 || card.is_edge_only() || card.tint[3] == 0 {
            continue;
        }
        let m = card.model;
        let center = vec3(m[3], m[7], m[11]);
        let u = vec3(m[0], m[4], m[8]) * (frame.card.x * 0.5);
        let v = vec3(m[1], m[5], m[9]) * (frame.card.y * 0.5);
        let mut far = [f32::NEG_INFINITY; 2];
        let mut top = f32::NEG_INFINITY;
        let mut bottom = f32::INFINITY;
        for p in [
            center - u - v,
            center - u + v,
            center + u - v,
            center + u + v,
        ] {
            let ray = eye.xyz() - p * eye.w;
            let point = (p + ray * ((floor - p.z) / ray.z)) / scale;
            far[0] = far[0].max(-point.x);
            far[1] = far[1].max(point.x);
            top = top.max(point.y);
            bottom = bottom.min(point.y);
        }
        // The opening narrows towards the land rows. Continue along a
        // tangent near the end of the arch to avoid a sudden jump when
        // the nearest corner leaves the slot.
        let radius = model::HALF_HEIGHT;
        let near = bottom.max(-top).max(0.);
        let y = near.min(0.985 * radius);
        let chord = (radius * radius - y * y).sqrt();
        let setback = radius - chord + (near - y) * y / chord;
        for side in 0..2 {
            reach[side] = reach[side].max(far[side] - setback);
        }
    }
    // Follow the animated row directly so seeking and reversing a replay
    // produce the same pose. Start early and ease into both end stops.
    let stroke = |x: f32| {
        let t = ((x - model::LIP + 66.) / 300.).clamp(0., 1.);
        250. * t * t * (3. - 2. * t)
    };
    [-stroke(reach[0]), stroke(reach[1]), 0., 0.]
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

pub(super) struct Scene {
    vertices: wgpu::Buffer,
    count: u32,
    surface: wgpu::RenderPipeline,
    caster: wgpu::RenderPipeline,
    crystal: wgpu::RenderPipeline,
}

impl Scene {
    pub(super) fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        frame: &wgpu::BindGroupLayout,
        light: &wgpu::BindGroupLayout,
        shadow: &Shadow,
        map: &ShadowMap,
    ) -> Self {
        let mesh = model::instruments();
        let vertices = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("observatory"),
            contents: bytemuck::cast_slice(&mesh),
            usage: wgpu::BufferUsages::VERTEX,
        });
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("observatory"),
            source: wgpu::ShaderSource::Wgsl(
                [SHADER, include_str!("observatory.wgsl")].concat().into(),
            ),
        });
        let caster_layout = shadow.pipeline.get_bind_group_layout(1);
        let pipeline = |caster: bool, glass: bool| {
            let label = Some(if caster {
                "instrument shadows"
            } else {
                "observatory"
            });
            let groups = if caster {
                [None, Some(&caster_layout)]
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
                        attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x2, 3 => Float32x3],
                    })],
                },
                fragment: (!caster).then_some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some(if glass { "crystal_fragment" } else { "instrument_fragment" }),
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                    targets: &targets,
                }),
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: DEPTH,
                    depth_write_enabled: Some(true),
                    depth_compare: Some(wgpu::CompareFunction::Less),
                    stencil: wgpu::StencilState::default(),
                    bias: if caster { wgpu::DepthBiasState {
                        constant: map.bias, slope_scale: map.slope_bias, clamp: 0.0,
                    }} else { wgpu::DepthBiasState::default() },
                }),
                multisample: wgpu::MultisampleState {
                    count: if caster { 1 } else { SAMPLES },
                    ..Default::default()
                },
                multiview_mask: None,
                cache: None,
            })
        };
        Self {
            vertices,
            count: mesh.len() as u32,
            surface: pipeline(false, false),
            caster: pipeline(true, false),
            crystal: pipeline(false, true),
        }
    }

    pub(super) fn draw(&self, pass: &mut wgpu::RenderPass<'_>, caster: bool) {
        pass.set_pipeline(if caster { &self.caster } else { &self.surface });
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.draw(6..self.count, 0..1);
        // The glass transmits the key light and closes the depth buffer
        // at exactly the same height as a conventional table.
        if !caster {
            pass.set_pipeline(&self.crystal);
            pass.draw(0..6, 0..1);
        }
    }
}
