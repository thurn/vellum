//! The clockwork tabletop. One immutable mesh is seen from both the camera and
//! the key light. Its surface is flush with the old floor, including on phones.
mod model;
mod motion;

use std::sync::atomic::{AtomicU64, Ordering};

use kit_frame::frame::{Band, Frame, Material, sprites};
use wgpu::util::DeviceExt;

use super::{DEPTH, Enhanced, SHADER, shadow};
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
    let (scale, _, height) = kit_frame::frame::clockwork_fit(frame.view_projection);
    [darkness, scale, height, z]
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

static NEXT_MESH_ID: AtomicU64 = AtomicU64::new(1);

pub(crate) struct Scene {
    motion: motion::Motion,
    vertices: wgpu::Buffer,
    count: u32,
    mesh_id: u64,
    /// The mesh rearranged for the shared library the latest frame named, made when a shared
    /// table first appears or its library moves by a rack tooth. A table whose players each
    /// have their own library never makes it.
    shared: Option<(model::Cradle, wgpu::Buffer, u32, u64)>,
    /// Whether the latest frame's table is shared, so that `draw` and `cast` use `shared`.
    arranged: bool,
    surface: wgpu::RenderPipeline,
    lighting: Lighting,
    crystal: wgpu::RenderPipeline,
}

fn mesh(device: &wgpu::Device, cradle: Option<model::Cradle>) -> (wgpu::Buffer, u32, u64) {
    let mesh = model::instruments(cradle);
    let vertices = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("observatory"),
        contents: bytemuck::cast_slice(&mesh),
        usage: wgpu::BufferUsages::VERTEX,
    });
    let id = NEXT_MESH_ID.fetch_add(1, Ordering::Relaxed);
    (vertices, mesh.len() as u32, id)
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
        mobile: bool,
    ) -> Self {
        let (vertices, count, mesh_id) = mesh(device, None);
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
        let surface = tier.map_or("instrument_baseline", |_| "instrument_fragment");
        let samples = tier.map_or(1, |tier| tier.tuning.enhanced.samples);
        let mut shading = wgpu::PipelineCompilationOptions::default();
        if mobile && tier.is_some() {
            shading.constants = &[("MOBILE_OBSERVATORY", 1.0)];
        }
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
                    compilation_options: shading.clone(),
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
                    count: if caster { 1 } else { samples },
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
            mesh_id,
            shared: None,
            arranged: false,
            surface: pipeline(false, false),
            lighting: if tier.is_some() {
                Lighting::Enhanced(pipeline(true, false))
            } else {
                Lighting::Baseline(groups)
            },
            crystal: pipeline(false, true),
        }
    }

    /// Follows `frame`'s table: on a table whose players share one library, the left side opens
    /// into a tall vertical bay holding the three-pile shared column (`model::Cradle`).
    pub(crate) fn arrange(&mut self, device: &wgpu::Device, frame: &Frame) {
        let column = frame
            .draws
            .iter()
            .take(frame.opaque as usize)
            .find_map(|draw| draw.cradle().zip(draw.cradle_span()));
        let [_, scale, _, z] = placement(frame, floor(frame), 0.);
        // The platters go where the lines of sight through the shared piles meet the platter
        // plane, so both library and graveyard sit cleanly inside the mechanism on every layout.
        let cradle = column.filter(|_| scale > 0.).map(|(seen, span)| {
            let height = z + model::PLATTER * scale.min(1.);
            let inv = frame.view_projection.inverse();
            let onto_platter = |ndc: glam::Vec2| {
                let near = inv.project_point3(ndc.extend(0.));
                let far = inv.project_point3(ndc.extend(1.));
                let t = (height - near.z) / (far.z - near.z);
                glam::Vec2::new(near.x + (far.x - near.x) * t, near.y + (far.y - near.y) * t)
            };
            let lib = onto_platter(seen);
            let gy_top = onto_platter(seen + glam::Vec2::new(0., span));
            let (_, shift, _) = kit_frame::frame::clockwork_fit(frame.view_projection);
            model::Cradle::under(lib.x / scale - lib.x.signum() * shift, gy_top.y / scale)
        });
        self.arranged = cradle.is_some();
        if let Some(cradle) = cradle
            && self
                .shared
                .as_ref()
                .is_none_or(|(made, ..)| *made != cradle)
        {
            let (vertices, count, id) = mesh(device, Some(cradle));
            self.shared = Some((cradle, vertices, count, id));
        }
    }

    /// Half-height of the shared-pile vertical bay in model units, or `0.` on a standard table.
    pub(super) fn bay_half(&self) -> f32 {
        self.shared
            .as_ref()
            .filter(|_| self.arranged)
            .map_or(0., |(cradle, ..)| cradle.bay_half())
    }

    /// Puts the racks back to unknown, so the next frame starts them at rest (`Motion::travel`).
    pub(crate) fn settle(&mut self) {
        self.motion = motion::Motion::default();
    }

    /// Identifies the vertex buffer currently drawn and cast into the shadow map.
    pub(super) fn shadow_mesh_id(&self) -> u64 {
        match &self.shared {
            Some((_, _, _, id)) if self.arranged => *id,
            _ => self.mesh_id,
        }
    }

    fn vertices(&self) -> (&wgpu::Buffer, u32) {
        match &self.shared {
            Some((_, vertices, count, _)) if self.arranged => (vertices, *count),
            _ => (&self.vertices, self.count),
        }
    }

    pub(super) fn cast(&self, pass: &mut wgpu::RenderPass<'_>) {
        let Lighting::Enhanced(caster) = &self.lighting else {
            unreachable!("only Enhanced draws a shadow map");
        };
        let (vertices, count) = self.vertices();
        pass.set_pipeline(caster);
        pass.set_vertex_buffer(0, vertices.slice(..));
        pass.draw(6..count, 0..1);
    }

    pub(crate) fn draw(&self, pass: &mut wgpu::RenderPass<'_>, slot: usize) {
        if let Lighting::Baseline(groups) = &self.lighting {
            pass.set_bind_group(1, &groups[slot], &[]);
        }
        let (vertices, count) = self.vertices();
        pass.set_pipeline(&self.surface);
        pass.set_vertex_buffer(0, vertices.slice(..));
        pass.draw(6..count, 0..1);
        // The glass transmits light and closes the depth buffer at the table plane.
        pass.set_pipeline(&self.crystal);
        pass.draw(0..6, 0..1);
    }
}
