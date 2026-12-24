//! The Enhanced tier's renderer (docs/vellum-3d.md, "The Enhanced tier"): the same draw list as
//! the Baseline tier, drawn with optional MSAA, a shadow map, lighting
//! and bloom. Menu pipelines are created on the first menu frame.
//!
//! A frame is drawn in four steps: the shadow map (`shadow::Shadow::draw`); the main pass over
//! every record before the flat layer, resolved or drawn directly into the frame's target; bloom
//! (`bloom::Bloom::apply`), on the resolved picture; then the flat layer, in a pass of one sample
//! that loads the resolved picture, with the Baseline tier's flat-layer pipelines, so that text
//! and ordinary panels are drawn exactly as in Baseline. A menu reuses the shadow
//! map and blur textures after the table resolves, before drawing the flat layer.
//!
//! The shading of each step lives in a file of its own, Rust and WGSL alike: `shadow`,
//! `light` and `bloom`.

pub(crate) mod bloom;
mod light;
pub(crate) mod menu;
pub(crate) mod observatory;
mod shadow;
pub(crate) mod vfx;

use std::num::NonZeroU64;
use std::sync::atomic::AtomicBool;

use kit_base::data::lighting::Lighting;
use kit_frame::frame::Frame;

use crate::count::{self, FragmentCounter};
use crate::draw::Draws;
use crate::pipeline::{DEPTH, Pipelines, Shape, pipeline_set};

use self::bloom::Bloom;
use self::shadow::Shadow;
use self::vfx::Vfx;

/// Two samples are outside WebGPU's guarantees. Both querying the adapter and
/// enabling its format features on the device are necessary to use them.
pub(crate) fn profile_features(adapter: &wgpu::Adapter, mobile: bool) -> wgpu::Features {
    if mobile {
        adapter.features() & wgpu::Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES
    } else {
        wgpu::Features::empty()
    }
}

/// Format support stays fixed across watched edits of the lighting file.
pub(crate) struct Profile {
    mobile: bool,
    samples: wgpu::TextureFormatFeatureFlags,
}

impl Profile {
    pub(crate) fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        mobile_adapter: Option<&wgpu::Adapter>,
    ) -> Self {
        let features = device.features();
        let flags = |format: wgpu::TextureFormat| {
            if let Some(adapter) = mobile_adapter
                && features.contains(wgpu::Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES)
            {
                adapter.get_texture_format_features(format).flags
            } else {
                format.guaranteed_format_features(features).flags
            }
        };
        let color = flags(format);
        let samples = if color.contains(wgpu::TextureFormatFeatureFlags::MULTISAMPLE_RESOLVE) {
            color & flags(DEPTH)
        } else {
            wgpu::TextureFormatFeatureFlags::empty()
        };
        Self {
            mobile: mobile_adapter.is_some(),
            samples,
        }
    }

    pub(crate) fn lighting(&self, lighting: Lighting) -> Lighting {
        let mut lighting = lighting.effective(self.mobile);
        lighting.enhanced.samples = [4, 2, 1]
            .into_iter()
            .find(|&count| {
                count <= lighting.enhanced.samples && self.samples.sample_count_supported(count)
            })
            .unwrap_or(1);
        lighting
    }

    pub(crate) fn mobile(&self) -> bool {
        self.mobile
    }
}

/// Where `Lit` starts in a frame's uniform buffer: after the Baseline uniforms, at the largest
/// offset alignment a device may ask of a uniform binding.
pub(crate) const LIT_OFFSET: u64 = 256;
/// The size of `Lit`.
const LIT: u64 = size_of::<Lit>() as u64;

/// The Enhanced shader: the Baseline shader, whose functions it reuses, followed by the Enhanced
/// entry points and shading. Each Enhanced material is shaded by a function named
/// `shade_<material>_lit`, or `shade_particle`, which the shader cost test counts by name.
pub const SHADER: &str = concat!(
    include_str!("../shader.wgsl"),
    include_str!("entry.wgsl"),
    include_str!("light.wgsl"),
    include_str!("shadow.wgsl"),
    include_str!("particle.wgsl"),
);

/// The Enhanced uniforms, bind group 1's binding 0, written each frame after the Baseline ones.
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct Lit {
    /// From the table's space to the key light's clip space, for the shadow map.
    light_view_projection: [f32; 16],
    /// The direction toward the key light times its strength, and the ambient term in w.
    key: [f32; 4],
    /// The camera's position in the table's space, and the sheen's strength in w.
    eye: [f32; 4],
    /// The direction toward the fill light times its strength, and the sheen's power in w.
    fill: [f32; 4],
    /// How much of the color a fragment in full shadow loses (`shadow.darkness`), in x.
    shade: [f32; 4],
    /// A flash on the table, in table coordinates and linear RGB.
    flash: [[f32; 4]; 2],
    travel: [f32; 4],
    gaps: [[f32; 2]; 2],
    wheels: [f32; 4],
    upper: [f32; 4],
    mirror: [[f32; 4]; 3],
}

impl Lit {
    /// The lights of `frame`, from `tuning`.
    pub(crate) fn of(
        frame: &Frame,
        tuning: &Lighting,
        table: Option<&mut observatory::Scene>,
        floor: Option<f32>,
    ) -> Self {
        let shade = observatory::placement(frame, floor, tuning.shadow.darkness);
        let bay_half = table.as_deref().map_or(0., observatory::Scene::bay_half);
        let mut upper = [0.; 4];
        let travel = table.map_or([0.; 4], |scene| {
            scene.travel(frame, shade[1], floor, &mut upper)
        });
        let lights = light::lights(frame, tuning);
        let key = tuning.shadow.toward_light();
        Self {
            light_view_projection: shadow::light_view_projection(frame, key, floor.is_some())
                .to_cols_array(),
            key: lights.key.to_array(),
            eye: lights.eye.to_array(),
            fill: lights.fill.to_array(),
            shade,
            travel,
            upper,
            gaps: frame.table_gaps.map(|row| row.map(|x| x.unwrap_or(1e6))),
            wheels: floor.map_or([0.; 4], |_| {
                let (_, shift, _) = kit_frame::frame::clockwork_fit(frame.view_projection);
                [shift, frame.winding[0], frame.winding[1], bay_half]
            }),
            mirror: floor.map_or([[0.; 4]; 3], |_| observatory::mirror(frame)),
            flash: floor.map_or([[0.0; 4]; 2], |_| observatory::flash(frame)),
        }
    }
}

const _: () = assert!(LIT == 272);

/// At one sample the main pass writes the output directly and needs only depth.
struct Targets {
    color: Option<wgpu::TextureView>,
    depth: wgpu::TextureView,
    width: u32,
    height: u32,
}

/// The Enhanced tier's pipelines and the textures they draw with.
pub(crate) struct Enhanced {
    /// The main pass uses the profile's sample count. The flat layer always uses
    /// the Baseline tier's single-sample pipelines.
    pipelines: Pipelines,
    /// Unlit main-pass pipelines (`vs` + `fs_unlit`, same sample count, no shadow map).
    unlit: Pipelines,
    /// Dedicated pipelines for procedural Enhanced VFX (`Material::Vfx`).
    vfx: Vfx,
    /// The layout of bind group 1: `Lit`, the shadow map and its comparison sampler.
    layout: wgpu::BindGroupLayout,
    shadow: Shadow,
    bloom: Bloom,
    menu: Option<menu::Passes>,
    comparison: wgpu::Sampler,
    /// Bind group 1 for each of the renderer's slots, by `Slot::index`: each names the `Lit`
    /// in that slot's uniform buffer.
    groups: Vec<wgpu::BindGroup>,
    targets: Option<Targets>,
    format: wgpu::TextureFormat,
    /// The tuning the lights, the shadow map and bloom were made with.
    pub(crate) tuning: Lighting,
}

/// Scaled offscreen target and upscaler used when the 3D scene renders at a lower resolution
/// than the native-resolution flat UI layer.
#[derive(Clone, Copy)]
pub(crate) struct SplitTarget<'a> {
    pub(crate) scene: &'a wgpu::TextureView,
    pub(crate) upscale: &'a crate::scale::Upscale,
}

impl Enhanced {
    /// The Enhanced tier for a device drawing into targets of `format`, or `None` when the
    /// device was made with less than wgpu's default limits (`Limits::Downlevel`).
    /// `layout` is bind group 0's,
    /// `uniforms` the uniform buffer of each of the renderer's slots, in order, and `tuning` the
    /// lights, shadow map and bloom.
    pub(crate) fn new<'a>(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        layout: &wgpu::BindGroupLayout,
        uniforms: impl Iterator<Item = &'a wgpu::Buffer>,
        tuning: Lighting,
    ) -> Option<Self> {
        Self::new_until(
            device,
            format,
            layout,
            uniforms,
            tuning,
            &AtomicBool::new(false),
        )
    }

    /// As `new`, and also `None` once `stop` is set, which is read between pipelines.
    pub(crate) fn new_until<'a>(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        layout: &wgpu::BindGroupLayout,
        uniforms: impl Iterator<Item = &'a wgpu::Buffer>,
        tuning: Lighting,
        stop: &AtomicBool,
    ) -> Option<Self> {
        if !wgpu::Limits::default().check_limits(&device.limits()) {
            return None;
        }
        let lit_layout = lit_layout(device);
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("enhanced"),
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let shape = Shape {
            shader: &shader,
            entry_points: ("vs_lit", "fs_lit"),
            format,
            samples: tuning.enhanced.samples,
        };
        let pipelines = pipeline_set(device, &[layout, &lit_layout], &shape, stop)?;
        let unlit_shape = Shape {
            shader: &shader,
            entry_points: ("vs", "fs_unlit"),
            format,
            samples: tuning.enhanced.samples,
        };
        let unlit = pipeline_set(device, &[layout], &unlit_shape, stop)?;
        let comparison = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("shadow map"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            compare: Some(wgpu::CompareFunction::LessEqual),
            ..Default::default()
        });
        let uniforms: Vec<&wgpu::Buffer> = uniforms.collect();
        let mut enhanced = Self {
            pipelines,
            unlit,
            vfx: Vfx::new(device, format, layout, tuning.enhanced.samples, stop)?,
            layout: lit_layout,
            shadow: Shadow::new(device, &uniforms, &tuning.enhanced.shadow_map),
            bloom: Bloom::new(device, format, layout, tuning.enhanced.bloom),
            menu: None,
            comparison,
            groups: Vec::new(),
            targets: None,
            format,
            tuning,
        };
        enhanced.groups = uniforms
            .iter()
            .map(|buffer| enhanced.group(device, buffer))
            .collect();
        Some(enhanced)
    }

    /// Takes new tuning, as when a watched data file changes. The lights and darkness are read
    /// each frame; a new shadow map or bloom is made only when its own tuning changed, with the
    /// bind groups that name them. `layout` and `uniforms` are as for `new`.
    pub(crate) fn retune<'a>(
        &mut self,
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        uniforms: impl Iterator<Item = &'a wgpu::Buffer>,
        tuning: Lighting,
    ) {
        if self.tuning.enhanced.samples != tuning.enhanced.samples {
            *self = Self::new(device, self.format, layout, uniforms, tuning)
                .expect("the device limits have not changed");
            return;
        }
        let old = std::mem::replace(&mut self.tuning, tuning);
        if old.enhanced.bloom != tuning.enhanced.bloom {
            self.bloom = Bloom::new(device, self.format, layout, tuning.enhanced.bloom);
        }
        if old.enhanced.shadow_map != tuning.enhanced.shadow_map {
            let uniforms: Vec<&wgpu::Buffer> = uniforms.collect();
            self.shadow = Shadow::new(device, &uniforms, &tuning.enhanced.shadow_map);
            self.groups = uniforms
                .iter()
                .map(|buffer| self.group(device, buffer))
                .collect();
        }
    }

    /// Bind group 1 for the slot whose uniform buffer is `uniforms`.
    fn group(&self, device: &wgpu::Device, uniforms: &wgpu::Buffer) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("lit"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                        buffer: uniforms,
                        offset: LIT_OFFSET,
                        size: NonZeroU64::new(LIT),
                    }),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&self.shadow.view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&self.comparison),
                },
            ],
        })
    }

    /// Records the frame `draws` describes into `encoder`, ending in `view`, and returns how
    /// many draw calls every pass took and the menu lighting for any records above a backdrop.
    /// The flat layer uses the Baseline pipelines from `layer` and a single-sample depth buffer
    /// `layer_depth` the size of `view`.
    /// When `split` is `Some`, the 3D main pass and bloom render at `draws.width` by
    /// `draws.height` into `split.scene`, upscale (with bloom) into `view`, and the flat layer
    /// renders at `draws.display` resolution onto `view`. `counter`, when present, counts the
    /// fragments every pass shades.
    #[expect(
        clippy::too_many_arguments,
        reason = "each is a separate input of the frame"
    )]
    pub(crate) fn render(
        &mut self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        draws: &Draws,
        view: &wgpu::TextureView,
        split: Option<SplitTarget<'_>>,
        layer: &Pipelines,
        layer_depth: &wgpu::TextureView,
        counter: Option<&FragmentCounter>,
    ) -> (u32, Option<menu::Lighting<'_>>) {
        let mut draw_calls = self.shadow.draw(encoder, draws, counter);
        // Bloom's targets are made with the main pass's, on the first frame of a size, so that
        // the first frame with a glow, often the first of a script, makes none.
        self.bloom.size_targets(device, draws.width, draws.height);
        let targets = self.targets(device, draws.width, draws.height);
        let scene_view = split.as_ref().map_or(view, |target| target.scene);
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("enhanced"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: targets.color.as_ref().unwrap_or(scene_view),
                    depth_slice: None,
                    resolve_target: targets.color.as_ref().map(|_| scene_view),
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: if targets.color.is_some() {
                            wgpu::StoreOp::Discard
                        } else {
                            wgpu::StoreOp::Store
                        },
                    },
                })],
                depth_stencil_attachment: Some(depth_attachment(&targets.depth)),
                timestamp_writes: draws.timestamps(crate::GpuPass::Main),
                occlusion_query_set: None,
                multiview_mask: None,
            });
            let Some(group) = self.groups.get(draws.slot.index) else {
                debug_assert!(false, "no bind group for slot {}", draws.slot.index);
                return (draw_calls, None);
            };
            pass.set_bind_group(1, group, &[]);
            count::begin(counter, &mut pass);
            draw_calls += draws.draw_table(&mut pass);
            draw_calls += draws.record_with(&mut pass, 0..draws.frame.layer, |run| {
                (!run.pass.is_layer()).then(|| {
                    if run.vfx {
                        self.vfx.pipeline(run.pass)
                    } else if run.lit {
                        &self.pipelines[run.pass as usize]
                    } else {
                        &self.unlit[run.pass as usize]
                    }
                })
            });
            count::end(counter, &mut pass);
        }
        if let Some(target) = &split {
            let bloomed = self
                .bloom
                .apply(encoder, draws, None, self.vfx.bloom(), counter);
            if let Some(calls) = bloomed {
                draw_calls += calls;
            }
            target.upscale.paint(
                encoder,
                view,
                bloomed.map(|_| self.bloom.composite()),
                counter,
            );
            draw_calls += 1;
        } else if let Some(calls) =
            self.bloom
                .apply(encoder, draws, Some(view), self.vfx.bloom(), counter)
        {
            draw_calls += calls;
        }
        let (calls, prepared) = self.prepare_menu(device, encoder, draws, counter);
        draw_calls += calls;
        if draws.frame.layer < draws.kept {
            let layer_draws = if split.is_some() {
                Draws {
                    width: draws.display[0],
                    height: draws.display[1],
                    ..*draws
                }
            } else {
                *draws
            };
            draw_calls += prepared.draw(encoder, &layer_draws, view, layer, layer_depth, counter);
        }
        (draw_calls, prepared.lighting())
    }
}

impl menu::FlatLayer<'_> {
    fn draw(
        self,
        encoder: &mut wgpu::CommandEncoder,
        draws: &Draws,
        view: &wgpu::TextureView,
        layer: &Pipelines,
        layer_depth: &wgpu::TextureView,
        counter: Option<&FragmentCounter>,
    ) -> u32 {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("flat layer"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(depth_attachment(layer_depth)),
            timestamp_writes: draws.timestamps(crate::GpuPass::FlatLayer),
            occlusion_query_set: None,
            multiview_mask: None,
        });
        count::begin(counter, &mut pass);
        let calls = match self {
            Self::Menu(lighting) => draws.record_menu(
                &mut pass,
                layer,
                draws.frame.layer..draws.kept,
                Some(lighting),
            ),
            Self::Plain(vfx) => {
                draws.record_with(&mut pass, draws.frame.layer..draws.kept, |run| {
                    run.pass.is_layer().then(|| {
                        if run.vfx {
                            vfx
                        } else {
                            &layer[run.pass as usize]
                        }
                    })
                })
            }
        };
        count::end(counter, &mut pass);
        calls
    }
}

impl Enhanced {
    /// The main pass's targets for a target `width` by `height`, made again only when the size
    /// changes.
    fn targets(&mut self, device: &wgpu::Device, width: u32, height: u32) -> &Targets {
        if self
            .targets
            .as_ref()
            .is_none_or(|targets| (targets.width, targets.height) != (width, height))
        {
            let texture = |label, format| {
                device
                    .create_texture(&wgpu::TextureDescriptor {
                        label: Some(label),
                        size: wgpu::Extent3d {
                            width,
                            height,
                            depth_or_array_layers: 1,
                        },
                        mip_level_count: 1,
                        sample_count: self.tuning.enhanced.samples,
                        dimension: wgpu::TextureDimension::D2,
                        format,
                        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                        view_formats: &[],
                    })
                    .create_view(&wgpu::TextureViewDescriptor::default())
            };
            self.targets = Some(Targets {
                color: (self.tuning.enhanced.samples > 1)
                    .then(|| texture("enhanced color", self.format)),
                depth: texture("enhanced depth", DEPTH),
                width,
                height,
            });
        }
        self.targets.as_ref().expect("just made")
    }

    /// Frees the main pass's and bloom's targets, which the next frame makes again
    /// (docs/vellum-3d.md, "Hosts": "Low memory").
    pub(crate) fn low_memory(&mut self) {
        self.targets = None;
        self.bloom.low_memory();
    }
}

/// A depth attachment cleared to the far plane and not kept after its pass.
fn depth_attachment(view: &wgpu::TextureView) -> wgpu::RenderPassDepthStencilAttachment<'_> {
    wgpu::RenderPassDepthStencilAttachment {
        view,
        depth_ops: Some(wgpu::Operations {
            load: wgpu::LoadOp::Clear(1.0),
            store: wgpu::StoreOp::Discard,
        }),
        stencil_ops: None,
    }
}

/// The layout of bind group 1: `Lit`, the shadow map and its comparison sampler.
fn lit_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("lit"),
        entries: &[
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: NonZeroU64::new(LIT),
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Depth,
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 2,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison),
                count: None,
            },
        ],
    })
}

#[cfg(test)]
mod tests {
    use glam::Affine3A;
    use glam::camera::rh::proj::directx;
    use kit_base::atlas::Tier;
    use kit_frame::frame::{Band, Draw, Frame, FrameBuilder};

    use crate::{Limits, Renderer, Target};

    /// The first Enhanced frame of a size makes every target a later frame of that size can
    /// need, bloom's among them, even when it has no glow to bloom. Otherwise the first frame
    /// with a glow, often the first frame of a script, would make textures and bind
    /// groups, a stall on a slow device at the moment an animation starts.
    #[test]
    fn the_first_enhanced_frame_makes_bloom_targets_without_a_glow() {
        check_targets(false, 2048, (32, 24), 9, 100);
        check_targets(true, 1024, (16, 12), 5, 85);
    }

    fn check_targets(mobile: bool, shadow: u32, bloom: (u32, u32), taps: usize, scale: u32) {
        let lighting = crate::test_lighting();
        let mut renderer = Renderer::headless_for_profile(Limits::Default, lighting, mobile)
            .expect("a GPU adapter");
        renderer.set_lighting(lighting);
        assert!(renderer.enhanced_available(), "no Enhanced support");
        let mut frame = Frame::with_capacity(0, 1, 0);
        let mut builder =
            FrameBuilder::new(&mut frame, Tier::Enhanced, glam::Vec2::new(63.0, 88.0));
        builder.camera(directx::orthographic(
            -100.0, 100.0, -100.0, 100.0, -100.0, 100.0,
        ));
        builder.draw(
            Band::Opaque,
            Draw::table(Affine3A::IDENTITY, [90, 90, 90, 255]),
        );
        let frame = builder.finish();
        let mut target = Target::offscreen(&renderer, 64, 48);
        renderer.render(frame, &mut target);
        let enhanced = renderer.enhanced.as_ref().expect("the Enhanced tier");
        let map = enhanced.shadow.view.texture().size();
        assert_eq!((map.width, map.height), (shadow, shadow));
        assert_eq!(enhanced.bloom.target_size(), Some(bloom));
        assert_eq!(enhanced.tuning.enhanced.bloom.taps, taps);
        assert_eq!(enhanced.tuning.enhanced.render_scale, scale);
        let targets = enhanced.targets.as_ref().unwrap();
        let samples = targets.depth.texture().sample_count();
        assert_eq!(
            targets
                .color
                .as_ref()
                .map(|view| view.texture().sample_count()),
            (samples > 1).then_some(samples)
        );
        if mobile {
            assert!(matches!(samples, 1 | 2));
        } else {
            assert_eq!(samples, 4);
        }
    }

    #[test]
    fn mobile_uses_two_samples_only_when_supported() {
        use wgpu::TextureFormatFeatureFlags as Flags;
        let lighting = crate::test_lighting();
        for (samples, expected) in [(Flags::MULTISAMPLE_X4, 1), (Flags::MULTISAMPLE_X2, 2)] {
            let profile = super::Profile {
                mobile: true,
                samples,
            };
            assert_eq!(profile.lighting(lighting).enhanced.samples, expected);
        }
    }
}
