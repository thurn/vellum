//! The full-screen backdrop filter (`kit_frame::frame::Backdrop`): the records before the filter
//! are drawn into an offscreen picture the size of the frame. When blurred, that picture is
//! downsampled into smaller sRGB targets and blurred across and down with bloom's precomputed
//! separable Gaussian, then composited into the frame's target with the color filters. When only
//! color filters apply (`blur == 0`), a single composite pass reads the offscreen picture
//! directly.
//!
//! The blur operates on sRGB values, as `WebKit` blurs; linear targets are encoded as sRGB once
//! during downsample (or composite) and decoded once after the color filters.

use kit_frame::frame::Backdrop;
use wgpu::util::DeviceExt;

use crate::count::{self, FragmentCounter};
use crate::enhanced::bloom::{self, Uniforms as BlurUniforms, WEIGHTS};
use crate::screen;

/// The format of the downsampled blur targets: sRGB values, stored as they are.
const SMALL: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

/// The uniforms of `downsample` and `composite` in `backdrop.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
struct Uniforms {
    flags: [f32; 4],
    rows: [[f32; 4]; 3],
}

const _: () = assert!(size_of::<Uniforms>() == 64);

/// The full-resolution offscreen picture that records before the filter draw into.
struct Drawn {
    view: wgpu::TextureView,
    group: wgpu::BindGroup,
    size: [u32; 2],
}

/// The downsampled blur targets and their bind groups.
struct SmallTargets {
    size: [u32; 2],
    first: wgpu::TextureView,
    second: wgpu::TextureView,
    across: wgpu::BindGroup,
    down: wgpu::BindGroup,
    composite: wgpu::BindGroup,
}

/// The backdrop filter's pipelines, uniforms and offscreen targets.
pub(crate) struct Filter {
    downsample: wgpu::RenderPipeline,
    blur: wgpu::RenderPipeline,
    composite: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    blur_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    uniforms: wgpu::Buffer,
    directions: [wgpu::Buffer; 2],
    /// The frame's target format, which `drawn` takes too.
    format: wgpu::TextureFormat,
    drawn: Option<Drawn>,
    small: Option<SmallTargets>,
}

/// Inputs to [`Filter::apply`].
pub(crate) struct Apply<'a> {
    pub(crate) device: &'a wgpu::Device,
    pub(crate) queue: &'a wgpu::Queue,
    pub(crate) encoder: &'a mut wgpu::CommandEncoder,
    pub(crate) output: &'a wgpu::TextureView,
    pub(crate) timestamps: Option<wgpu::RenderPassTimestampWrites<'a>>,
    pub(crate) counter: Option<&'a FragmentCounter>,
}

impl Filter {
    /// The backdrop filter for frames drawn into targets of `format`.
    pub(crate) fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let shader = screen::shader(device, "backdrop", include_str!("backdrop.wgsl"));
        let blur_shader = screen::shader(device, "backdrop blur", bloom::SHADER);
        let layout = layout(device);
        let blur_layout = bloom::layout(device);
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("backdrop"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let blur_pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("backdrop blur"),
            bind_group_layouts: &[Some(&blur_layout)],
            immediate_size: 0,
        });
        let downsample = screen::pipeline(
            device,
            "backdrop downsample",
            &shader,
            Some(&pipeline_layout),
            "downsample",
            SMALL,
            None,
        );
        let blur = screen::pipeline(
            device,
            "backdrop blur",
            &blur_shader,
            Some(&blur_pipeline_layout),
            "blur",
            SMALL,
            None,
        );
        let composite = screen::pipeline(
            device,
            "backdrop composite",
            &shader,
            Some(&pipeline_layout),
            "composite",
            format,
            None,
        );
        let uniforms = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("backdrop"),
            contents: bytemuck::bytes_of(&<Uniforms as bytemuck::Zeroable>::zeroed()),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let directions = ["backdrop across", "backdrop down"].map(|label| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size: size_of::<BlurUniforms>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("backdrop"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        Self {
            downsample,
            blur,
            composite,
            layout,
            blur_layout,
            sampler,
            uniforms,
            directions,
            format,
            drawn: None,
            small: None,
        }
    }

    /// The picture the records before the filter are drawn into, for a frame `width` by
    /// `height`, made when there is none of that size.
    pub(crate) fn drawn(
        &mut self,
        device: &wgpu::Device,
        width: u32,
        height: u32,
    ) -> wgpu::TextureView {
        if let Some(drawn) = &self.drawn
            && drawn.size == [width, height]
        {
            return drawn.view.clone();
        }
        let view = texture(device, "backdrop drawn", self.format, [width, height]);
        let group = self.backdrop_group(device, &view);
        self.drawn = Some(Drawn {
            view: view.clone(),
            group,
            size: [width, height],
        });
        view
    }

    /// Records the blur and color filters of `backdrop` into `render.encoder`, from the picture
    /// `drawn` returned into `render.output`, which every texel of is written. Returns the draw
    /// calls it took.
    pub(crate) fn apply(&mut self, render: Apply<'_>, backdrop: &Backdrop) -> u32 {
        let Apply {
            device,
            queue,
            encoder,
            output: view,
            timestamps,
            counter,
        } = render;
        let Some(drawn) = &self.drawn else {
            debug_assert!(
                false,
                "the backdrop's pictures are made before it is applied"
            );
            return 0;
        };
        let size = drawn.size;
        let sigma = backdrop.blur.max(0.0);
        let linear = f32::from(u8::from(self.format.is_srgb()));
        let rows = backdrop.color.map(|[r, g, b]| [r, g, b, 0.0]);
        if sigma <= 0.0 {
            let uniforms = Uniforms {
                flags: [linear, linear, 0.0, 0.0],
                rows,
            };
            queue.write_buffer(&self.uniforms, 0, bytemuck::bytes_of(&uniforms));
            let mut pass = screen::pass(encoder, "backdrop", view, screen::CLEAR, timestamps);
            count::begin(counter, &mut pass);
            pass.set_pipeline(&self.composite);
            pass.set_bind_group(0, &drawn.group, &[]);
            pass.draw(0..3, 0..1);
            count::end(counter, &mut pass);
            return 1;
        }
        // Downsample by at least 2x so the Gaussian fits within `WEIGHTS` precomputed taps.
        let step = (3.0 * sigma / (WEIGHTS - 1) as f32).ceil().max(2.0);
        let small = [
            ((size[0] as f32 / step).ceil() as u32).max(1),
            ((size[1] as f32 / step).ceil() as u32).max(1),
        ];
        self.resize_small(device, small);
        let drawn = self.drawn.as_ref().expect("drawn target exists");
        let targets = self.small.as_ref().expect("small targets exist");
        // `downsample` reads `flags.z` (encode sRGB if linear); `composite` reads `flags.y`
        // (decode sRGB if linear) and leaves `flags.x` zero because `targets.first` is sRGB.
        let uniforms = Uniforms {
            flags: [0.0, linear, linear, 0.0],
            rows,
        };
        queue.write_buffer(&self.uniforms, 0, bytemuck::bytes_of(&uniforms));
        for (axis, buffer) in self.directions.iter().enumerate() {
            let mut direction = [0.0; 2];
            direction[axis] = 1.0;
            let deviation = sigma * small[axis] as f32 / size[axis] as f32;
            let radius = ((3.0 * deviation).ceil() as usize).min(WEIGHTS - 1);
            let blur = BlurUniforms::blur(direction, deviation, radius);
            queue.write_buffer(buffer, 0, bytemuck::bytes_of(&blur));
        }
        let [start, end] = crate::gpu_timing::split_timestamps(timestamps);
        for (label, target, pipeline, group, writes) in [
            (
                "backdrop downsample",
                &targets.first,
                &self.downsample,
                &drawn.group,
                start,
            ),
            (
                "backdrop across",
                &targets.second,
                &self.blur,
                &targets.across,
                None,
            ),
            (
                "backdrop down",
                &targets.first,
                &self.blur,
                &targets.down,
                None,
            ),
            (
                "backdrop composite",
                view,
                &self.composite,
                &targets.composite,
                end,
            ),
        ] {
            let mut pass = screen::pass(encoder, label, target, screen::CLEAR, writes);
            count::begin(counter, &mut pass);
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, group, &[]);
            pass.draw(0..3, 0..1);
            count::end(counter, &mut pass);
        }
        4
    }

    /// Frees the pictures, which the next frame with a backdrop filter makes again.
    pub(crate) fn low_memory(&mut self) {
        self.drawn = None;
        self.small = None;
    }

    fn resize_small(&mut self, device: &wgpu::Device, size: [u32; 2]) {
        if self
            .small
            .as_ref()
            .is_some_and(|targets| targets.size == size)
        {
            return;
        }
        let first = texture(device, "backdrop small first", SMALL, size);
        let second = texture(device, "backdrop small second", SMALL, size);
        let blur_group = |buffer: &wgpu::Buffer, view| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("backdrop blur"),
                layout: &self.blur_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: buffer.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::Sampler(&self.sampler),
                    },
                ],
            })
        };
        let across = blur_group(&self.directions[0], &first);
        let down = blur_group(&self.directions[1], &second);
        let composite = self.backdrop_group(device, &first);
        self.small = Some(SmallTargets {
            size,
            first,
            second,
            across,
            down,
            composite,
        });
    }

    fn backdrop_group(&self, device: &wgpu::Device, view: &wgpu::TextureView) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("backdrop"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: self.uniforms.as_entire_binding(),
                },
            ],
        })
    }
}

fn texture(
    device: &wgpu::Device,
    label: &str,
    format: wgpu::TextureFormat,
    [width, height]: [u32; 2],
) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
        .create_view(&wgpu::TextureViewDescriptor::default())
}

/// The layout of the downsample and composite passes: filtered source, linear sampler and uniforms.
fn layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("backdrop"),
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
            wgpu::BindGroupLayoutEntry {
                binding: 2,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
        ],
    })
}
