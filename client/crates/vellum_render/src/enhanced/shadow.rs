//! The Enhanced tier's shadow map (docs/vellum-3d.md, "The Enhanced tier": "A shadow map"),
//! sampled by `lit_by_key` in `shadow.wgsl`.
//!
//! Cards on the table and cards held by the pointer cast shadows of their true shape onto the
//! table and cards below them. Both tiers use the same directional key light. Enhanced draws
//! the cards into a depth map from the light's point of view, using an orthographic projection
//! fitted to the visible table. In the observatory the clockwork also casts into this map. Sprites never cast.
//!
//! The map's size and depth biases are `enhanced.shadow_map` in `data/client/lighting.json`.
//! How dark its shadows are is `shadow.darkness`, the contact shadows' opacity too, which
//! `Lit::shade` hands to `shadow.wgsl`.

use std::num::NonZeroU64;

use glam::camera::rh::{proj::directx, view::look_to_mat4};
use glam::{Mat4, Vec3, Vec4, Vec4Swizzles};
use kit_base::data::lighting::ShadowMap;
use kit_frame::frame::{Band, Frame, Material, Mesh};

use super::{LIT, LIT_OFFSET, SHADER};
use crate::count::{self, FragmentCounter};
use crate::draw::Draws;
use crate::mesh::Vertex;
use crate::pipeline::{DEPTH, RECORD};
use crate::runs::runs;

/// The heights, in millimetres, of the slab of table the map is fitted to: cards lie and fly
/// mostly between them.
const SLAB: [f32; 2] = [0.0, 60.0];
/// How far, in millimetres along the light, the map reaches past the slab's lowest point, so
/// that a table drawn a little below height 0 is inside it.
const BELOW: f32 = 10.0;

/// The mesh attributes `vs_shadow` reads: the position and the uv.
const MESH_ATTRIBUTES: [wgpu::VertexAttribute; 2] = [
    wgpu::VertexAttribute {
        format: wgpu::VertexFormat::Float32x2,
        offset: 0,
        shader_location: 0,
    },
    wgpu::VertexAttribute {
        format: wgpu::VertexFormat::Float32x2,
        offset: 8,
        shader_location: 1,
    },
];

/// The record's fields `vs_shadow` reads, at the offsets `Draw` lays them out: the three rows
/// of the transform, `uv`, whose second says a card record draws only its edge strip, `layer`
/// with `material` and `flags`, the tint, whose opacity decides whether the card casts, and the
/// params, whose first is a card's dissolve.
const RECORD_ATTRIBUTES: [wgpu::VertexAttribute; 7] = [
    wgpu::VertexAttribute {
        format: wgpu::VertexFormat::Float32x4,
        offset: 0,
        shader_location: 4,
    },
    wgpu::VertexAttribute {
        format: wgpu::VertexFormat::Float32x4,
        offset: 16,
        shader_location: 5,
    },
    wgpu::VertexAttribute {
        format: wgpu::VertexFormat::Float32x4,
        offset: 32,
        shader_location: 6,
    },
    wgpu::VertexAttribute {
        format: wgpu::VertexFormat::Uint16x4,
        offset: 48,
        shader_location: 7,
    },
    wgpu::VertexAttribute {
        format: wgpu::VertexFormat::Uint16x2,
        offset: 56,
        shader_location: 8,
    },
    wgpu::VertexAttribute {
        format: wgpu::VertexFormat::Unorm8x4,
        offset: 60,
        shader_location: 9,
    },
    wgpu::VertexAttribute {
        format: wgpu::VertexFormat::Float32x4,
        offset: 64,
        shader_location: 10,
    },
];

/// The shadow pass writes the map and Baseline uses no map. Both bind
/// just the lighting uniforms from each frame slot.
pub(super) fn uniform_groups(
    device: &wgpu::Device,
    uniforms: &[&wgpu::Buffer],
) -> (wgpu::BindGroupLayout, Vec<wgpu::BindGroup>) {
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("table lighting"),
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: NonZeroU64::new(LIT),
            },
            count: None,
        }],
    });
    let groups = uniforms
        .iter()
        .map(|buffer| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("table lighting"),
                layout: &layout,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                        buffer,
                        offset: LIT_OFFSET,
                        size: NonZeroU64::new(LIT),
                    }),
                }],
            })
        })
        .collect();
    (layout, groups)
}

/// The shadow map and what draws it.
pub(crate) struct Shadow {
    /// The map, bound as bind group 1's binding 1.
    pub(crate) view: wgpu::TextureView,
    /// The depth-only pipeline that draws the cards into the map.
    pub(super) pipeline: wgpu::RenderPipeline,
    /// The map pass's bind group 1 for each of the renderer's slots, by `Slot::index`, each
    /// naming the `Lit` in that slot's uniform buffer. Made with the map, at startup.
    groups: Vec<wgpu::BindGroup>,
    /// Deterministic fingerprint of the inputs written into `view`, or `None` when the map must
    /// be redrawn (startup, retune, or after a menu pass overwrote `view`).
    fingerprint: Option<u64>,
}

impl Shadow {
    /// The shadow map `map` describes, its pipeline, and its pass's bind group for each slot
    /// whose uniform buffer is in `uniforms`, in order.
    pub(crate) fn new(device: &wgpu::Device, uniforms: &[&wgpu::Buffer], map: &ShadowMap) -> Self {
        let view = device
            .create_texture(&wgpu::TextureDescriptor {
                label: Some("shadow map"),
                size: wgpu::Extent3d {
                    width: map.size,
                    height: map.size,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: DEPTH,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
            .create_view(&wgpu::TextureViewDescriptor::default());
        let (layout, groups) = uniform_groups(device, uniforms);
        Self {
            view,
            pipeline: pipeline(device, &layout, map),
            groups,
            fingerprint: None,
        }
    }

    /// Marks the stored shadow map stale so the next table frame redraws it.
    pub(super) fn invalidate(&mut self) {
        self.fingerprint = None;
    }

    /// Records the shadow map's pass for the frame `draws` describes into `encoder`, and returns
    /// how many draw calls it took: one for each run of card-mesh records on the table or
    /// held by the pointer. Returns 0 and skips the pass when the shadow-casting inputs match
    /// the map already stored in `self.view`.
    /// `counter`, when present, counts the pass's fragments, of which a depth-only pass has none.
    pub(crate) fn draw(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        draws: &Draws,
        counter: Option<&FragmentCounter>,
    ) -> u32 {
        let current = fingerprint(draws);
        if current.is_some() && current == self.fingerprint {
            return 0;
        }
        let Some(group) = self.groups.get(draws.slot.index) else {
            debug_assert!(
                false,
                "no shadow map bind group for slot {}",
                draws.slot.index
            );
            return 0;
        };
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("shadow map"),
            color_attachments: &[],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &self.view,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: draws.timestamps(crate::GpuPass::Shadow),
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(1, group, &[]);
        pass.set_vertex_buffer(0, draws.vertices.slice(..));
        pass.set_index_buffer(draws.indices.slice(..), wgpu::IndexFormat::Uint16);
        let indices = draws.ranges[Mesh::Card as usize].clone();
        let mut draw_calls = 0;
        count::begin(counter, &mut pass);
        let dragged =
            draws.frame.bands[Band::Dragged as usize]..draws.frame.bands[Band::Foreground as usize];
        for run in runs(draws.frame) {
            if run.edge_at.is_some() {
                continue;
            }
            // A blended card is drawn with its soft edge, and casts as the card it is.
            if run.mesh != Mesh::Card as u8 && run.mesh != Mesh::CardEdge as u8 {
                continue;
            }
            // Held table cards use the flat pass for paint order. A run can also
            // contain previews and foreground overlays, which have no table position.
            let mut records = run.records.start..run.records.end.min(draws.kept);
            if run.pass.is_layer() {
                records.start = records.start.max(dragged.start);
                records.end = records.end.min(dragged.end);
            }
            if records.is_empty() {
                continue;
            }
            // As `Draws::record` binds them: from the run's offset, starting at instance 0.
            let bytes = u64::from(records.start) * RECORD..u64::from(records.end) * RECORD;
            pass.set_vertex_buffer(1, draws.slot.instances.slice(bytes));
            pass.draw_indexed(indices.clone(), 0, 0..records.len() as u32);
            draw_calls += 1;
        }
        if let Some(scene) = draws.table {
            scene.cast(&mut pass);
            draw_calls += 1;
        }
        count::end(counter, &mut pass);
        self.fingerprint = current;
        draw_calls
    }
}

/// Deterministic 64-bit FNV-1a hasher for shadow-map invalidation without heap allocation.
struct Hasher(u64);

impl Hasher {
    const fn new() -> Self {
        Self(0xcbf2_9ce4_8422_2325)
    }

    fn bytes(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.0 ^= u64::from(byte);
            self.0 = self.0.wrapping_mul(0x0100_0000_01b3);
        }
    }

    fn u8(&mut self, value: u8) {
        self.bytes(&[value]);
    }

    fn u64(&mut self, value: u64) {
        self.bytes(&value.to_le_bytes());
    }

    fn f32(&mut self, value: f32) {
        // Treat -0.0 and +0.0 identically so signed zero does not trigger a redundant redraw.
        let bits = if value == 0.0 {
            0.0_f32.to_bits()
        } else {
            value.to_bits()
        };
        self.bytes(&bits.to_le_bytes());
    }

    fn f32s(&mut self, values: &[f32]) {
        for &value in values {
            self.f32(value);
        }
    }
}

/// Fingerprints every input read by `vs_shadow` and `instrument_shadow`.
fn fingerprint(draws: &Draws) -> Option<u64> {
    let lit = draws.lit?;
    let mut hasher = Hasher::new();
    hasher.f32s(&lit.light_view_projection);
    if let Some(scene) = draws.table {
        hasher.u8(1);
        hasher.u64(scene.shadow_mesh_id());
        hasher.f32(lit.shade[1]);
        hasher.f32(lit.shade[3]);
        hasher.f32s(&lit.travel);
        hasher.f32s(&lit.wheels);
        hasher.f32s(&lit.upper);
    } else {
        hasher.u8(0);
    }
    let dragged =
        draws.frame.bands[Band::Dragged as usize]..draws.frame.bands[Band::Foreground as usize];
    let mut caster_count = 0_u64;
    for run in runs(draws.frame) {
        if run.edge_at.is_some() {
            continue;
        }
        if run.mesh != Mesh::Card as u8 && run.mesh != Mesh::CardEdge as u8 {
            continue;
        }
        let mut records = run.records.start..run.records.end.min(draws.kept);
        if run.pass.is_layer() {
            records.start = records.start.max(dragged.start);
            records.end = records.end.min(dragged.end);
        }
        if records.is_empty() {
            continue;
        }
        for record in &draws.frame.draws[records.start as usize..records.end as usize] {
            if record.material != Material::Card as u8
                || record.tint[3] < 128
                || record.is_edge_only()
            {
                continue;
            }
            hasher.f32s(&record.model);
            hasher.u8(record.tint[3]);
            hasher.f32(record.params[0]);
            caster_count += 1;
        }
    }
    hasher.u64(caster_count);
    Some(hasher.0)
}

/// The depth-only pipeline that draws cards into the map: `vs_shadow`, no fragment stage, the
/// depth biases of `map`, and no culling, because a card turned over still casts.
fn pipeline(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    map: &ShadowMap,
) -> wgpu::RenderPipeline {
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("shadow map"),
        source: wgpu::ShaderSource::Wgsl(SHADER.into()),
    });
    // Bind group 0, which `vs_shadow` does not read, is left out of the layout.
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("shadow map"),
        bind_group_layouts: &[None, Some(layout)],
        immediate_size: 0,
    });
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("shadow map"),
        layout: Some(&pipeline_layout),
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs_shadow"),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            buffers: &[
                Some(wgpu::VertexBufferLayout {
                    array_stride: size_of::<Vertex>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &MESH_ATTRIBUTES,
                }),
                Some(wgpu::VertexBufferLayout {
                    array_stride: RECORD,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &RECORD_ATTRIBUTES,
                }),
            ],
        },
        fragment: None,
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleList,
            cull_mode: None,
            ..Default::default()
        },
        depth_stencil: Some(wgpu::DepthStencilState {
            format: DEPTH,
            depth_write_enabled: Some(true),
            depth_compare: Some(wgpu::CompareFunction::Less),
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState {
                constant: map.bias,
                slope_scale: map.slope_bias,
                clamp: 0.0,
            },
        }),
        multisample: wgpu::MultisampleState::default(),
        multiview_mask: None,
        cache: None,
    })
}

/// From the table's space to the key light's clip space for `frame`: an orthographic projection
/// along the key light, which lies toward `key`, fitted across the light to the slab of table between the heights in
/// `SLAB` that the camera sees, and along it from that slab's lowest point up to the highest
/// point of the camera's frustum, so that every card the camera sees can cast into the map.
pub(crate) fn light_view_projection(frame: &Frame, key: Vec3, recessed: bool) -> Mat4 {
    let view = look_to_mat4(Vec3::ZERO, -key, Vec3::Y);
    let (corners, top) = frustum(frame.view_projection);
    let mut low = Vec3::splat(f32::INFINITY);
    let mut high = Vec3::splat(f32::NEG_INFINITY);
    // The movement sits up to 38 mm below the glass.
    let bottom = if recessed { -40.0 } else { SLAB[0] };
    for point in slab(&corners, [bottom, SLAB[1]]) {
        let seen = view.transform_point3(point);
        // The highest caster that could shade this point lies up the light from it, at `top`.
        let caster = view.transform_point3(point + key * ((top - point.z).max(0.0) / key.z));
        low = low.min(seen).min(caster);
        high = high.max(seen).max(caster);
    }
    if !low.is_finite() || !high.is_finite() {
        // The camera sees none of the slab: nothing it sees lies on the table.
        return Mat4::IDENTITY;
    }
    // The light looks down its negative z, so a point's distance from it is -z.
    directx::orthographic(low.x, high.x, low.y, high.y, -high.z, -low.z + BELOW) * view
}

/// The eight corners of the frustum `view_projection` sees, in the table's space, near
/// corners first, and the height of the highest.
fn frustum(view_projection: Mat4) -> ([Vec3; 8], f32) {
    let inverse = view_projection.inverse();
    let mut corners = [Vec3::ZERO; 8];
    for (index, corner) in corners.iter_mut().enumerate() {
        let x = if index & 1 == 0 { -1.0 } else { 1.0 };
        let y = if index & 2 == 0 { -1.0 } else { 1.0 };
        let z = if index & 4 == 0 { 0.0 } else { 1.0 };
        let point = inverse * Vec4::new(x, y, z, 1.0);
        *corner = point.xyz() / point.w;
    }
    let top = corners
        .iter()
        .map(|corner| corner.z)
        .fold(SLAB[1], f32::max);
    (corners, top)
}

/// The points where the four edges of the frustum with `corners` (near corners first) cross
/// the slab between the given heights: the ends of each edge's part inside the slab.
fn slab(corners: &[Vec3; 8], heights: [f32; 2]) -> impl Iterator<Item = Vec3> + '_ {
    (0..4).flat_map(move |edge| {
        let (near, far) = (corners[edge], corners[edge + 4]);
        let rise = far.z - near.z;
        let (enter, leave) = if rise.abs() < f32::EPSILON {
            if (heights[0]..=heights[1]).contains(&near.z) {
                (0.0, 1.0)
            } else {
                (1.0, 0.0)
            }
        } else {
            let [a, b] = heights.map(|height| (height - near.z) / rise);
            (a.min(b).max(0.0), a.max(b).min(1.0))
        };
        let inside = enter <= leave;
        [enter, leave]
            .into_iter()
            .filter(move |_| inside)
            .map(move |t| near.lerp(far, t))
    })
}
