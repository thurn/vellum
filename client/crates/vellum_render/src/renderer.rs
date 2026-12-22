//! The renderer: draws a frame's draw list in the Baseline tier (docs/vellum-3d.md, "The
//! Baseline tier"), or in the Enhanced tier when the frame asks for it and the device allows it
//! (`enhanced`). The records are uploaded as the instance buffer unchanged, then drawn one
//! instanced call per run of records that share a pass, a mesh, a texture array and a clip:
//! the opaque records with a depth buffer, then the blended ones, tested against it on the
//! table and untested in the flat layer.

use kit_base::atlas::{FaceSize, Tier};
use kit_base::data::lighting::Lighting;
use kit_base::table_scene::{TABLE_SCENES, TableScene};
use kit_frame::frame::{Frame, Mesh};
use vellum_assets::Format;
use wgpu::util::DeviceExt;

use crate::atlas::Atlas;
use crate::backdrop::Filter;
use crate::count::FragmentCounter;
use crate::draw::{Draws, baseline_pass, over_pass};
use crate::enhanced::{
    Enhanced, LIT_OFFSET, Lit, Profile, SplitTarget, observatory, profile_features,
};
use crate::faces::{COMPRESSION, FaceArray, Waiting, empty_arrays, supported};
use crate::mesh::meshes;
use crate::panel_blur::{self, PanelBlur};
use crate::pipeline::{DEPTH, Pipelines, RECORD, bind_group_layout, pipelines};
use crate::scale::{self, SceneSize, Upscale};
use crate::slots::{Slots, mapped_features};
use crate::target::Target;
use glam::Vec2;
use kit_frame::frame::PaintTable;

mod composition;
mod over_under;
mod uploads;
mod warmup;

use composition::FinalPass;

/// How many records the instance buffer holds: the most a frame of the engine's largest board
/// holds (`kit_frame::frame::DRAWS`), so that the buffer is made once, at startup, and never
/// again during play.
const RECORDS: u64 = kit_frame::frame::DRAWS as u64;
/// The Baseline uniforms' size: the view and projection, the target's size, the shake, and
/// whether the frame has masks.
const UNIFORMS: u64 = 96;
/// Where the frame's paint table (`kit_frame::frame::PaintTable`) starts in the uniform
/// buffer: after the Enhanced tier's `Lit`, at the next offset a uniform binding may start at.
const PAINT_OFFSET: u64 = 768;
/// The paint table's size.
pub(crate) const PAINT_TABLE: u64 = size_of::<PaintTable>() as u64;
/// The size of a frame's uniform buffer: the Baseline uniforms, the Enhanced tier's `Lit` at
/// `LIT_OFFSET`, then the paint table at `PAINT_OFFSET`.
const UNIFORM_BUFFER: u64 = PAINT_OFFSET + PAINT_TABLE;

const _: () = assert!(LIT_OFFSET + size_of::<Lit>() as u64 <= PAINT_OFFSET);

/// The limits a headless device is created with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Limits {
    /// wgpu's default limits.
    Default,
    /// Default limits with the Linux desktop's asynchronous Enhanced setup.
    Deferred,
    /// wgpu's downlevel limits for OpenGL ES 3.0 and WebGL 2: the floor's feature set, so that
    /// a shader or buffer the floor could not run fails with a validation error.
    Downlevel,
}

/// What one call to `Renderer::render` did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Drawn {
    pub draw_calls: u32,
}

/// Draws frames. The upscale pipeline is created the first time render scale is reduced.
pub struct Renderer {
    pub(crate) device: wgpu::Device,
    pub(crate) queue: wgpu::Queue,
    pub(crate) format: wgpu::TextureFormat,
    pipelines: Pipelines,
    menu: Option<crate::menu::Menu>,
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    /// The buffers frames write their uniforms and records into, with their bind groups.
    pub(crate) slots: Slots,
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    /// The index range of each mesh, by `Mesh` value.
    ranges: [std::ops::Range<u32>; Mesh::COUNT],
    /// The card size the card meshes in `vertices` were built at.
    card: Vec2,
    /// The board-size and full-size card face arrays, by `FaceSize` value.
    faces: [FaceArray; 2],
    /// The atlas of glyph pages and shapes.
    atlas: Atlas,
    /// The table is built only for frames with a floor, at the active sample count.
    table: Option<observatory::Scene>,
    /// The gameplay background `table` was built for (`Frame::table_scene`).
    table_scene: TableScene,
    profile: Profile,
    lighting: Lighting,
    /// The lighting uniforms written for the most recent `write_scene` call.
    last_lit: Option<Lit>,
    /// Faces that arrived during play, waiting to be uploaded (`hold`).
    waiting: Waiting,
    /// The format of the full-size array that `low_memory` freed, which the next full-size
    /// upload makes again, empty.
    freed_full: Option<Format>,
    depth: Option<(wgpu::TextureView, u32, u32)>,
    /// The Enhanced tier, on a device that can draw it.
    pub(crate) enhanced: Option<Enhanced>,
    /// The backdrop filter, for frames that ask for one (`Frame::backdrop`).
    backdrop: Filter,
    inset: crate::inset::Compositor,
    panel_blur: Option<PanelBlur>,
    warmup: warmup::Warmup,
    render_scale: u32,
    upscale: Option<Upscale>,
    /// Present when the renderer counts the fragments each frame shades.
    pub(crate) counter: Option<FragmentCounter>,
    /// The GPU adapter's name and backend, for logs.
    pub(crate) adapter: String,
    /// The instance and adapter of a renderer that draws to a surface, for the surfaces a phone
    /// host supplies after losing one.
    pub(crate) gpu: Option<(wgpu::Instance, wgpu::Adapter)>,
    /// The first fault the device's handlers recorded (`faults::watch`).
    pub(crate) faults: crate::faults::Faults,
    /// How many upcoming presents report `DrawFailure::Lost` for tests (`VELLUM_TEST_LOSE_DEVICE`).
    #[cfg(debug_assertions)]
    pub(crate) test_lost_presents: u8,
}

impl Renderer {
    /// A renderer drawing into targets of `target_format`, with the Enhanced tier's lights,
    /// shadow map and bloom from `lighting` (`data/client/lighting.json`). The board-size face
    /// array starts with the placeholder back alone, until `set_faces` lists the match's faces.
    #[must_use]
    pub fn new(
        device: wgpu::Device,
        queue: wgpu::Queue,
        target_format: wgpu::TextureFormat,
        lighting: Lighting,
    ) -> Self {
        Self::with_profile(device, queue, target_format, lighting, None, false)
    }

    pub(crate) fn with_profile(
        device: wgpu::Device,
        queue: wgpu::Queue,
        target_format: wgpu::TextureFormat,
        lighting: Lighting,
        mobile_adapter: Option<&wgpu::Adapter>,
        defer_enhanced: bool,
    ) -> Self {
        let profile = Profile::new(&device, target_format, mobile_adapter);
        let lighting = profile.lighting(lighting);
        let faults = crate::faults::watch(&device);
        let layout = bind_group_layout(&device);
        let pipelines = pipelines(&device, &layout, target_format);
        // Card faces are drawn smaller than their largest mipmap level almost everywhere, so
        // the sampler blends the two nearest levels (trilinear) rather than snapping to one: a
        // card a little under two thirds of its face's size would otherwise be drawn from the
        // half-size level, enlarged. Anisotropic filtering keeps a card that the camera's tilt
        // foreshortens sharp along its other axis. wgpu ignores the clamp on a device without
        // anisotropic filtering. The shader biases the level toward the larger one
        // (`PICTURE_LOD_BIAS` in `shader.wgsl`).
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("pictures"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            anisotropy_clamp: 4,
            ..Default::default()
        });
        // A frame's card size until the first frame says otherwise (`Frame::card`).
        let card = Vec2::ONE;
        let meshes = meshes(card);
        let vertices = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("meshes"),
            contents: bytemuck::cast_slice(&meshes.vertices),
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        });
        let indices = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("mesh indices"),
            contents: bytemuck::cast_slice(&meshes.indices),
            usage: wgpu::BufferUsages::INDEX,
        });
        let faces = empty_arrays(&device, &queue);
        let atlas = Atlas::new(&device);
        let slots = Slots::new(&device, UNIFORM_BUFFER, RECORDS * RECORD, |uniforms| {
            bind_groups(
                &device,
                &layout,
                uniforms,
                &sampler,
                [&faces[0].view, &faces[1].view, &atlas.view],
            )
        });
        let warmup = warmup::Warmup::new(&device, defer_enhanced);
        let enhanced = if warmup.pending() {
            None
        } else {
            Enhanced::new(&device, target_format, &layout, slots.uniforms(), lighting)
        };
        let backdrop = Filter::new(&device, target_format);
        let inset = crate::inset::Compositor::new(&device, target_format);
        let panel_blur = enhanced
            .as_ref()
            .map(|_| PanelBlur::new(&device, target_format));
        Self {
            device,
            queue,
            format: target_format,
            pipelines,
            layout,
            sampler,
            slots,
            vertices,
            indices,
            ranges: meshes.ranges,
            card,
            faces,
            atlas,
            table: None,
            table_scene: TableScene::default(),
            profile,
            lighting,
            last_lit: None,
            menu: None,
            waiting: Waiting::default(),
            freed_full: None,
            depth: None,
            enhanced,
            backdrop,
            inset,
            panel_blur,
            warmup,
            render_scale: scale::FULL,
            upscale: None,
            counter: None,
            adapter: "unknown".to_owned(),
            gpu: None,
            faults,
            #[cfg(debug_assertions)]
            test_lost_presents: crate::surface::initial_test_lost_presents(),
        }
    }

    /// A renderer on the default GPU adapter with no window or surface, drawing into offscreen
    /// targets of RGBA bytes, lit by `lighting`.
    pub fn headless(limits: Limits, lighting: Lighting) -> Result<Self, String> {
        Self::headless_for_profile(limits, lighting, false)
    }

    /// Like `headless`, with the same profile selection as the native host.
    pub fn headless_for_profile(
        limits: Limits,
        lighting: Lighting,
        mobile: bool,
    ) -> Result<Self, String> {
        Self::headless_with(limits, wgpu::Features::empty(), lighting, mobile)
            .map(|(renderer, _)| renderer)
    }

    /// A headless renderer that counts the fragments each frame shades, read with `fragments`
    /// (docs/vellum-3d.md, "What is counted"). It needs an adapter with pipeline statistics
    /// queries: Vulkan or DirectX 12, not Metal. The gate counts on Mesa's software Vulkan
    /// driver, whose count is exact and repeatable.
    pub fn counting(limits: Limits, lighting: Lighting) -> Result<Self, String> {
        let (mut renderer, adapter) = Self::headless_with(
            limits,
            wgpu::Features::PIPELINE_STATISTICS_QUERY,
            lighting,
            false,
        )?;
        renderer.counter = Some(FragmentCounter::new(&renderer.device, adapter));
        Ok(renderer)
    }

    /// A headless renderer with `features`, lit by `lighting`, and its adapter's name.
    fn headless_with(
        limits: Limits,
        features: wgpu::Features,
        lighting: Lighting,
        mobile: bool,
    ) -> Result<(Self, String), String> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            ..Default::default()
        }))
        .map_err(|error| format!("no GPU adapter: {error}"))?;
        let name = adapter.get_info().name;
        if !adapter.features().contains(features) {
            return Err(format!("the GPU adapter {name:?} lacks {features:?}"));
        }
        // Under the floor's limits the device also leaves out the mapped frame buffers, which
        // OpenGL ES lacks, so that the tests run the path the floor takes.
        let (required_limits, mapped) = match limits {
            Limits::Default | Limits::Deferred => {
                (wgpu::Limits::default(), mapped_features(&adapter))
            }
            Limits::Downlevel => (
                wgpu::Limits::downlevel_webgl2_defaults(),
                wgpu::Features::empty(),
            ),
        };
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("vellum_render"),
            required_features: features
                | mapped
                | profile_features(&adapter, mobile)
                | (adapter.features() & COMPRESSION),
            required_limits,
            ..Default::default()
        }))
        .map_err(|error| format!("no GPU device: {error}"))?;
        // Stored as sRGB values and blended as they are, as a browser blends colors.
        let mut renderer = Self::with_profile(
            device,
            queue,
            wgpu::TextureFormat::Rgba8Unorm,
            lighting,
            mobile.then_some(&adapter),
            limits == Limits::Deferred,
        );
        renderer.adapter.clone_from(&name);
        Ok((renderer, name))
    }

    /// Whether the device was opened with the mobile Enhanced profile.
    #[must_use]
    pub fn mobile_profile(&self) -> bool {
        self.profile.mobile()
    }

    /// Whether it draws frames in `Tier::Enhanced` in that tier. A renderer that cannot, on a
    /// device made with the floor's limits, draws them in Baseline.
    #[must_use]
    pub fn enhanced_available(&self) -> bool {
        self.enhanced.is_some()
    }

    /// Lights later frames with `lighting`, as when a watched data file changes. Nothing is
    /// made when it equals the tuning in use, so a host may call it before every frame.
    pub fn set_lighting(&mut self, lighting: Lighting) {
        let lighting = self.profile.lighting(lighting);
        if self.lighting.enhanced.shadow_map != lighting.enhanced.shadow_map
            || self.lighting.enhanced.samples != lighting.enhanced.samples
        {
            self.table = None;
        }
        self.lighting = lighting;
        if let Some(enhanced) = &mut self.enhanced
            && enhanced.tuning != lighting
        {
            enhanced.retune(&self.device, &self.layout, self.slots.uniforms(), lighting);
        }
    }

    /// The name of the GPU adapter it draws with, as the driver gives it.
    #[must_use]
    pub fn adapter(&self) -> &str {
        &self.adapter
    }

    /// The name of the GPU adapter that counts fragments, or `None` for a renderer not made by
    /// `counting`.
    #[must_use]
    pub fn counting_adapter(&self) -> Option<&str> {
        self.counter
            .as_ref()
            .map(|counter| counter.adapter.as_str())
    }

    /// Waits for the GPU and returns how many times the fragment shader ran for the last frame
    /// drawn, or `None` for a renderer not made by `counting`.
    #[must_use]
    pub fn fragments(&self) -> Option<u64> {
        self.counter
            .as_ref()
            .map(|counter| counter.read(&self.device))
    }

    /// Forgets where the clockwork table's racks stand, so that the next frame that draws the
    /// table starts them at rest for its own cards. A rack eases toward the room the cards on
    /// the table need, so a frame from another scene leaves it where that scene's cards put
    /// it: the tier probe's 255 permanents extend both racks, and the start screen's first
    /// frames then drew them sliding back in. The pipelines and meshes are kept.
    pub fn settle_table(&mut self) {
        if let Some(table) = &mut self.table {
            table.settle();
        }
    }

    /// Blocks until the GPU has finished every frame submitted so far, for timing a frame from
    /// its submission to its end with the wall clock (docs/vellum-3d.md, "Measurements": GPU
    /// timestamps do not work on the Mac). The app calls it only in the tier probe at startup.
    /// It returns at once on a device that has failed, whose fault `fault` gives.
    pub fn finish(&self) {
        let _ = self.device.poll(wgpu::PollType::wait_indefinitely());
    }

    /// The compressed formats the device samples, in the order they are preferred. The face
    /// arrays are made in the first of them (`Format::choose`), and `vellum_assets`' workers are
    /// asked for the same one.
    #[must_use]
    pub fn formats(&self) -> Vec<Format> {
        supported(self.device.features())
    }

    /// Builds the card meshes again at `card`, the frame's card size, when it differs from the
    /// size they were built at, as it does once tuning loaded again changes it. The meshes keep
    /// their number of vertices, so the buffer is rewritten in place.
    pub(crate) fn fit_card_mesh(&mut self, card: Vec2) {
        if card == self.card {
            return;
        }
        let meshes = meshes(card);
        debug_assert_eq!(meshes.ranges, self.ranges);
        self.queue
            .write_buffer(&self.vertices, 0, bytemuck::cast_slice(&meshes.vertices));
        self.card = card;
    }

    /// Draws `frame` into `target`, cleared to black first.
    pub fn render(&mut self, frame: &Frame, target: &mut Target) -> Drawn {
        if self.faulted() {
            return Drawn::default();
        }
        self.fit_card_mesh(frame.card);
        let size = self.scene_size([target.width, target.height]);
        let kept = self.write_scene(frame, size);
        self.render_view(frame, kept, &target.view, size, None)
    }

    pub(crate) fn is_split_enhanced(&self, frame: &Frame, size: SceneSize) -> bool {
        size.raster != size.display && frame.tier == Tier::Enhanced && self.enhanced.is_some()
    }

    /// Writes `frame`'s uniforms, for its display and raster sizes, and its
    /// records into the next slot, and returns how many records it kept, or `None` when the
    /// device was lost. On Metal this may wait for the GPU to finish an earlier frame, so a
    /// window's frame calls it before it takes a drawable (`present_timed`): the wait then holds
    /// no drawable the next frame could need. The slot is drawn by `encode_scene`, or given
    /// back with `Slots::skip` when the frame is not drawn.
    pub(crate) fn write_scene(&mut self, frame: &Frame, size: SceneSize) -> Option<u32> {
        self.write_scene_with(frame, size, self.is_split_enhanced(frame, size))
    }

    pub(crate) fn write_scene_with(
        &mut self,
        frame: &Frame,
        size: SceneSize,
        layer_at_display: bool,
    ) -> Option<u32> {
        let tier = self
            .enhanced
            .as_ref()
            .filter(|_| frame.tier == Tier::Enhanced);
        let floor = observatory::floor(frame);
        // The built table serves frames in the same background and tier, so a resize or a new
        // frame keeps it and the console's `background <name>` or a tier change replaces it.
        if floor.is_some()
            && (self.table_scene != frame.table_scene
                || self
                    .table
                    .as_ref()
                    .is_none_or(|table| table.enhanced() != tier.is_some()))
        {
            self.table = Some(self.build_table(frame.table_scene, tier));
            self.table_scene = frame.table_scene;
        }
        if let Some(table) = self.table.as_mut().filter(|_| floor.is_some()) {
            table.arrange(&self.device, frame);
        }
        let lit = (tier.is_some() || floor.is_some())
            .then(|| Lit::of(frame, &self.lighting, self.table.as_mut(), floor));
        self.last_lit = lit;
        if !frame.menu_faces.is_empty() {
            self.menu
                .get_or_insert_with(|| crate::menu::Menu::new(&self.device, self.format))
                .write(&self.queue, frame, size.display);
        }
        let mut uniforms = [0_u8; UNIFORM_BUFFER as usize];
        let written = write_uniforms(frame, size, lit.as_ref(), layer_at_display, &mut uniforms);
        // A client made with `Config::LARGEST` never writes more records than the buffer holds.
        // Records past it are not drawn, rather than making a buffer during play.
        let kept = frame.draws.len().min(RECORDS as usize);
        debug_assert_eq!(
            kept,
            frame.draws.len(),
            "a frame holds more than {RECORDS} records"
        );
        let records: &[u8] = bytemuck::cast_slice(&frame.draws[..kept]);
        self.slots.write(
            &self.device,
            &self.queue,
            &uniforms[..written as usize],
            records,
        )?;
        Some(kept as u32)
    }

    /// Builds the gameplay background registered as `scene` (`TABLE_SCENES`) for `tier`. Every
    /// registered background has a scene here; the offscreen tabletop test draws each in both
    /// tiers.
    fn build_table(&self, scene: TableScene, tier: Option<&Enhanced>) -> observatory::Scene {
        debug_assert!(
            TABLE_SCENES.contains(&scene),
            "no scene is registered as {scene:?}"
        );
        // The observatory is the only registered background, so every key builds it. A second
        // background makes the table a choice of scene types, picked here by `scene`.
        let _ = scene;
        observatory::Scene::new(
            &self.device,
            self.format,
            &self.layout,
            &self.slots,
            tier,
            self.profile.mobile(),
        )
    }

    /// Encodes and submits the passes that draw `frame` into `view`, `width` by `height` physical
    /// pixels, from the slot `write_scene` just filled with its first `kept` records.
    #[expect(
        clippy::too_many_lines,
        reason = "scene encoding keeps disjoint borrows of `self` inline across passes"
    )]
    fn encode_scene(
        &mut self,
        frame: &Frame,
        kept: u32,
        view: &wgpu::TextureView,
        size: SceneSize,
        timing: Option<(&crate::GpuTimer, u64, &mut Option<u32>)>,
        last: FinalPass<'_>,
    ) -> Drawn {
        let [width, height] = size.raster;
        let enhanced = frame.tier == Tier::Enhanced && self.enhanced.is_some();
        let (split_scene, defer) = match last {
            FinalPass::Split { scene, defer } => (Some(scene), defer),
            FinalPass::Defer => (None, true),
            FinalPass::Direct | FinalPass::Upscale(_) => (None, false),
        };
        let output_size = if split_scene.is_some() {
            size.display
        } else {
            size.raster
        };
        let depth = self.depth_view(output_size[0], output_size[1]);
        let work = timing
            .as_ref()
            .and_then(|(timer, tick, _)| timer.begin(*tick));
        let draws = Draws {
            frame,
            lit: self.last_lit.as_ref(),
            table: observatory::floor(frame).and(self.table.as_ref()),
            menu: self.menu.as_ref().filter(|_| !frame.menu_faces.is_empty()),
            kept,
            slot: self.slots.take(),
            vertices: &self.vertices,
            indices: &self.indices,
            ranges: &self.ranges,
            width,
            height,
            display: size.display,
            timing: work.as_ref(),
        };
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        // With a backdrop filter, the records before it are drawn offscreen, then filtered into
        // `view`, and the rest of the flat layer is drawn over them.
        let backdrop_size = if split_scene.is_some() {
            SceneSize::new(size.display, scale::FULL)
        } else {
            size
        };
        let backdrop = active_backdrop(frame, backdrop_size, kept, enhanced);
        let offscreen = backdrop.map(|backdrop| {
            if let (Some(_), Some(blur)) = (backdrop.panel, &mut self.panel_blur) {
                blur.source(&self.device, output_size)
            } else {
                self.backdrop
                    .drawn(&self.device, output_size[0], output_size[1])
            }
        });
        let under = Draws {
            kept: backdrop.map_or(draws.kept, |backdrop| backdrop.at),
            ..draws
        };
        let into = offscreen.as_ref().unwrap_or(view);
        let counter = self.counter.as_ref();
        let mut draw_calls = match &mut self.enhanced {
            Some(tier) if enhanced => tier.render(
                &self.device,
                &mut encoder,
                &under,
                into,
                split_scene.map(|scene| SplitTarget {
                    scene,
                    upscale: self.upscale.as_ref().expect("upscale pipeline"),
                }),
                &self.pipelines,
                &depth,
                counter,
            ),
            _ => baseline_pass(&mut encoder, &under, into, &depth, &self.pipelines, counter),
        };
        if let Some(backdrop) = backdrop {
            if let (Some(panel), Some(blur)) = (backdrop.panel, &mut self.panel_blur) {
                draw_calls += blur.apply(
                    panel_blur::Apply {
                        device: &self.device,
                        queue: &self.queue,
                        encoder: &mut encoder,
                        source: into,
                        output: view,
                        size: output_size,
                        timestamps: draws.timestamps(crate::GpuPass::PanelBlur),
                        counter,
                    },
                    &backdrop,
                    panel,
                );
            } else {
                draw_calls += self.backdrop.apply(
                    crate::backdrop::Apply {
                        device: &self.device,
                        queue: &self.queue,
                        encoder: &mut encoder,
                        output: view,
                        timestamps: draws.timestamps(crate::GpuPass::PanelBlur),
                        counter,
                    },
                    &backdrop,
                );
            }
            let over_draws = Draws {
                width: output_size[0],
                height: output_size[1],
                ..draws
            };
            let lighting = self
                .enhanced
                .as_ref()
                .filter(|_| enhanced)
                .and_then(|tier| tier.menu_lighting(&over_draws));
            draw_calls += over_pass(
                &mut encoder,
                &over_draws,
                backdrop.at + u32::from(backdrop.panel.is_some()),
                view,
                &depth,
                (&self.pipelines, lighting),
                counter,
            );
        }
        let measured = timing
            .zip(work)
            .map(|((timer, _, pending), work)| (timer, pending, work));
        if let FinalPass::Upscale(output) = last {
            self.encode_upscale(&mut encoder, output);
            draw_calls += 1;
        }
        self.submit(encoder, measured, !defer);
        Drawn { draw_calls }
    }

    fn depth_view(&mut self, width: u32, height: u32) -> wgpu::TextureView {
        if let Some((view, w, h)) = &self.depth
            && (*w, *h) == (width, height)
        {
            return view.clone();
        }
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("depth"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: DEPTH,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        self.depth = Some((view.clone(), width, height));
        view
    }
}

/// Fills the part of the uniform buffer this frame reads and returns its length.
fn write_uniforms(
    frame: &Frame,
    size: SceneSize,
    lit: Option<&Lit>,
    layer_at_display: bool,
    uniforms: &mut [u8; UNIFORM_BUFFER as usize],
) -> u64 {
    let mut baseline = [0.0_f32; (UNIFORMS / 4) as usize];
    baseline[..16].copy_from_slice(&frame.view_projection.to_cols_array());
    let [width, height] = size.display;
    baseline[16..20].copy_from_slice(&[width as f32, height as f32, frame.shake.x, frame.shake.y]);
    baseline[20] = f32::from_bits(u32::from(frame.paints.masked));
    let display_per_raster = if layer_at_display {
        [1.0, 1.0]
    } else {
        size.raster_per_display().recip().to_array()
    };
    baseline[22..24].copy_from_slice(&display_per_raster);
    uniforms[..UNIFORMS as usize].copy_from_slice(bytemuck::cast_slice(&baseline));
    let mut written = UNIFORMS;
    if let Some(lighting) = lit {
        let lit = LIT_OFFSET as usize..LIT_OFFSET as usize + size_of::<Lit>();
        uniforms[lit.clone()].copy_from_slice(bytemuck::bytes_of(lighting));
        written = lit.end as u64;
    }
    // Only the part of the paint table the frame uses is written: none when it draws no
    // gradient or mask, whose records then read nothing of it.
    let paints = frame.paints.bytes();
    if !paints.is_empty() {
        let start = PAINT_OFFSET as usize;
        uniforms[start..start + paints.len()].copy_from_slice(paints);
        written = (start + paints.len()) as u64;
    }
    written
}

/// The index in `Renderer::faces` of the array for `size`.
fn face_array(size: FaceSize) -> usize {
    match size {
        FaceSize::Board => 0,
        FaceSize::Full => 1,
    }
}

fn bind_groups(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    uniforms: &wgpu::Buffer,
    sampler: &wgpu::Sampler,
    arrays: [&wgpu::TextureView; 3],
) -> [wgpu::BindGroup; 3] {
    arrays.map(|view| {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("pictures"),
            layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniforms.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                        buffer: uniforms,
                        offset: PAINT_OFFSET,
                        size: std::num::NonZeroU64::new(PAINT_TABLE),
                    }),
                },
            ],
        })
    })
}

const _: () = assert!(size_of::<kit_frame::frame::Draw>() as u64 == RECORD);

/// A bounded blur needs an Enhanced target and a panel record after the split.
fn active_backdrop(
    frame: &Frame,
    size: SceneSize,
    kept: u32,
    enhanced: bool,
) -> Option<kit_frame::frame::Backdrop> {
    frame
        .backdrop
        .filter(|backdrop| {
            backdrop.at <= kept && (backdrop.panel.is_none() || (enhanced && backdrop.at < kept))
        })
        .map(|backdrop| size.backdrop(backdrop))
}
