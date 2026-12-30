use iced::{Rectangle, mouse, wgpu as gpu, widget::shader};
// The shell owns one window. Diagnostic frame counts must include the
// animated shader repaints that do not issue a model update.
pub static BACKDROP_UPLOADS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

#[derive(Clone, Copy, Debug)]
pub struct Scene {
    pub time: f32,
    pub measure: bool,
    pub trace: bool,
    pub backdrop_start: Option<std::time::Instant>,
    pub params: [f32; 28],
    pub overlay: bool,
    pub active: bool,
    pub focus: bool,
    pub cursor: [f32; 2],
    pub fixed: bool,
    pub dashboard: bool,
}
impl<Message> shader::Program<Message> for Scene {
    type State = ();
    type Primitive = Self;
    fn draw(&self, _: &(), mouse: mouse::Cursor, b: Rectangle) -> Self {
        let mut scene = *self;
        if let Some(start) = scene.backdrop_start {
            scene.time = start.elapsed().as_secs_f32();
        }
        if let Some(p) = mouse.position_in(b) {
            scene.cursor = [2. * p.x / b.width - 1., 2. * p.y / b.height - 1.];
        }
        scene
    }
}
const UNIFORM_BYTES: u64 = 160 + 263 * 16;

pub struct Pipeline {
    uploads: gpu::util::StagingBelt,
    network: super::network::Network,
    pipeline: gpu::RenderPipeline,
    core: gpu::RenderPipeline,
    bg_pipeline: gpu::RenderPipeline,
    bg_blit_pipeline: gpu::RenderPipeline,
    core_group: gpu::BindGroup,
    group: gpu::BindGroup,
    bg_group: gpu::BindGroup,
    bg_tex_layout: gpu::BindGroupLayout,
    bg_samp: gpu::Sampler,
    bg_blit_group: gpu::BindGroup,
    bg_view: gpu::TextureView,
    bg_size: (u32, u32),
    format: gpu::TextureFormat,
    params: gpu::Buffer,
}
fn create_bg_target(
    device: &gpu::Device,
    format: gpu::TextureFormat,
    layout: &gpu::BindGroupLayout,
    sampler: &gpu::Sampler,
    size: (u32, u32),
) -> (gpu::TextureView, gpu::BindGroup) {
    let tex = device.create_texture(&gpu::TextureDescriptor {
        label: Some("Holographic backplate"),
        size: gpu::Extent3d {
            width: size.0,
            height: size.1,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: gpu::TextureDimension::D2,
        format,
        usage: gpu::TextureUsages::RENDER_ATTACHMENT | gpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });
    let view = tex.create_view(&Default::default());
    let group = device.create_bind_group(&gpu::BindGroupDescriptor {
        label: None,
        layout,
        entries: &[
            gpu::BindGroupEntry {
                binding: 0,
                resource: gpu::BindingResource::TextureView(&view),
            },
            gpu::BindGroupEntry {
                binding: 1,
                resource: gpu::BindingResource::Sampler(sampler),
            },
        ],
    });
    (view, group)
}
impl shader::Pipeline for Pipeline {
    fn new(device: &gpu::Device, _: &gpu::Queue, format: gpu::TextureFormat) -> Self {
        let module = device.create_shader_module(gpu::include_wgsl!("scene.wgsl"));
        let create = |entry, layout: Option<&gpu::PipelineLayout>, blend| {
            device.create_render_pipeline(&gpu::RenderPipelineDescriptor {
                label: Some("Holographic core"),
                layout,
                vertex: gpu::VertexState {
                    module: &module,
                    entry_point: Some("vertex"),
                    buffers: &[],
                    compilation_options: Default::default(),
                },
                fragment: Some(gpu::FragmentState {
                    module: &module,
                    entry_point: Some(entry),
                    compilation_options: Default::default(),
                    targets: &[Some(gpu::ColorTargetState {
                        format,
                        blend: Some(blend),
                        write_mask: gpu::ColorWrites::ALL,
                    })],
                }),
                primitive: Default::default(),
                depth_stencil: None,
                multisample: Default::default(),
                multiview: None,
                cache: None,
            })
        };
        let uniform_layout = device.create_bind_group_layout(&gpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[gpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: gpu::ShaderStages::VERTEX_FRAGMENT,
                ty: gpu::BindingType::Buffer {
                    ty: gpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let bg_tex_layout = device.create_bind_group_layout(&gpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                gpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: gpu::ShaderStages::FRAGMENT,
                    ty: gpu::BindingType::Texture {
                        sample_type: gpu::TextureSampleType::Float { filterable: true },
                        view_dimension: gpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                gpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: gpu::ShaderStages::FRAGMENT,
                    ty: gpu::BindingType::Sampler(gpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let bg_layout = device.create_pipeline_layout(&gpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[&uniform_layout],
            push_constant_ranges: &[],
        });
        let bg_blit_layout = device.create_pipeline_layout(&gpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[&uniform_layout, &bg_tex_layout],
            push_constant_ranges: &[],
        });
        let pipeline = create("pixel", None, gpu::BlendState::ALPHA_BLENDING);
        let core = create(
            "pixel",
            None,
            gpu::BlendState {
                color: gpu::BlendComponent {
                    src_factor: gpu::BlendFactor::SrcAlpha,
                    dst_factor: gpu::BlendFactor::One,
                    operation: gpu::BlendOperation::Add,
                },
                alpha: gpu::BlendState::ALPHA_BLENDING.alpha,
            },
        );
        let bg_pipeline = create("bg_pixel", Some(&bg_layout), gpu::BlendState::REPLACE);
        let bg_blit_pipeline = create("bg_blit", Some(&bg_blit_layout), gpu::BlendState::REPLACE);
        let params = device.create_buffer(&gpu::BufferDescriptor {
            label: None,
            size: UNIFORM_BYTES,
            usage: gpu::BufferUsages::UNIFORM | gpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind = |layout: &gpu::BindGroupLayout| {
            device.create_bind_group(&gpu::BindGroupDescriptor {
                label: None,
                layout,
                entries: &[gpu::BindGroupEntry {
                    binding: 0,
                    resource: params.as_entire_binding(),
                }],
            })
        };
        let bg_samp = device.create_sampler(&gpu::SamplerDescriptor {
            label: None,
            mag_filter: gpu::FilterMode::Linear,
            min_filter: gpu::FilterMode::Linear,
            address_mode_u: gpu::AddressMode::ClampToEdge,
            address_mode_v: gpu::AddressMode::ClampToEdge,
            ..Default::default()
        });
        let bg_size = (1, 1);
        let (bg_view, bg_blit_group) =
            create_bg_target(device, format, &bg_tex_layout, &bg_samp, bg_size);
        Self {
            uploads: gpu::util::StagingBelt::new(UNIFORM_BYTES),
            network: Default::default(),
            group: bind(&pipeline.get_bind_group_layout(0)),
            core_group: bind(&core.get_bind_group_layout(0)),
            bg_group: bind(&uniform_layout),
            bg_tex_layout,
            bg_samp,
            bg_blit_group,
            bg_view,
            bg_size,
            format,
            core,
            pipeline,
            bg_pipeline,
            bg_blit_pipeline,
            params,
        }
    }
}
impl shader::Primitive for Scene {
    type Pipeline = Pipeline;
    fn prepare(
        &self,
        p: &mut Pipeline,
        device: &gpu::Device,
        q: &gpu::Queue,
        b: &Rectangle,
        _: &shader::Viewport,
    ) {
        let _span = self
            .measure
            .then(|| super::ProbeSpan("shader_prepare", std::time::Instant::now()));
        #[cfg(windows)]
        super::native::painted();
        if self.measure && self.backdrop_start.is_some() {
            super::BACKDROP_FRAMES.lock().unwrap().push(self.time);
        }
        // Only the explicit diagnostic build can invalidate its own logical device.
        #[cfg(feature = "device-loss-test")]
        if self.time > 2.0 && std::env::var_os("SHELL_TEST_DEVICE_LOSS").is_some() {
            eprintln!("Diagnostic: destroying the preview wgpu device");
            device.destroy();
        }
        let mode = if self.overlay {
            -1.0
        } else if self.focus {
            2.0
        } else if self.active {
            1.0
        } else {
            0.0
        };
        let mut data = [0.; 40];
        data[..4].copy_from_slice(&[b.width, b.height, self.time, mode]);
        data[4..32].copy_from_slice(&self.params);
        // All pixels share the same moving light sources for this frame.
        let t = self.time;
        data[32..38].copy_from_slice(&[
            0.30 + 0.08 * (t * 0.05).sin(),
            0.20 + 0.07 * (t * 0.04).cos(),
            0.76 + 0.07 * (t * 0.035 + 2.).cos(),
            0.64 + 0.09 * (t * 0.045 + 1.).sin(),
            0.58 + 0.06 * (t * 0.03 + 4.).sin(),
            0.40 + 0.08 * (t * 0.025 + 3.).cos(),
        ]);
        let mut points = [[0.; 4]; 263];
        p.network
            .update(b, self.time, self.cursor, self.fixed, &mut points);
        data[31] = f32::from(self.dashboard);
        // Recycle upload storage. On Intel DX12 each Queue::write_buffer
        // retained a native allocation, even in a windowless repro.
        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let mut upload = p.uploads.write_buffer(
                &mut encoder,
                &p.params,
                0,
                gpu::BufferSize::new(UNIFORM_BYTES).unwrap(),
                device,
            );
            let (header, vertices) = upload.split_at_mut(size_of_val(&data));
            header.copy_from_slice(bytemuck::cast_slice(&data));
            vertices.copy_from_slice(bytemuck::cast_slice(&points));
        }
        if !self.overlay {
            let max_dim = device.limits().max_texture_dimension_2d.max(1);
            let size = (
                ((b.width * 0.25).ceil().max(1.) as u32).min(max_dim),
                ((b.height * 0.25).ceil().max(1.) as u32).min(max_dim),
            );
            if size != p.bg_size {
                let (view, group) =
                    create_bg_target(device, p.format, &p.bg_tex_layout, &p.bg_samp, size);
                p.bg_view = view;
                p.bg_blit_group = group;
                p.bg_size = size;
            }
            let mut pass = encoder.begin_render_pass(&gpu::RenderPassDescriptor {
                label: Some("Holographic backplate"),
                color_attachments: &[Some(gpu::RenderPassColorAttachment {
                    view: &p.bg_view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: gpu::Operations {
                        load: gpu::LoadOp::Clear(gpu::Color::BLACK),
                        store: gpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&p.bg_pipeline);
            pass.set_bind_group(0, &p.bg_group, &[]);
            pass.draw(0..6, 0..1);
        }
        p.uploads.finish();
        q.submit([encoder.finish()]);
        p.uploads.recall();
        if self.trace && self.backdrop_start.is_some() {
            BACKDROP_UPLOADS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
    }
    fn draw(&self, p: &Pipeline, pass: &mut gpu::RenderPass<'_>) -> bool {
        // Backplate, drifting network, Fibonacci sphere and three orbits.
        if self.overlay {
            pass.set_pipeline(&p.pipeline);
            pass.set_bind_group(0, &p.group, &[]);
            pass.draw(0..6, 0..1);
        } else {
            pass.set_pipeline(&p.bg_blit_pipeline);
            pass.set_bind_group(0, &p.bg_group, &[]);
            pass.set_bind_group(1, &p.bg_blit_group, &[]);
            pass.draw(0..6, 0..1);
            pass.set_pipeline(&p.pipeline);
            pass.set_bind_group(0, &p.group, &[]);
        }
        if !self.focus && !self.overlay && self.params[23] <= 1. {
            pass.draw(0..6, 6000..6000 + p.network.pairs);
            pass.draw(0..6, 1..264);
        }
        if !self.dashboard && !self.overlay {
            return true;
        }
        pass.set_pipeline(&p.core);
        pass.set_bind_group(0, &p.core_group, &[]);
        pass.draw(0..6, 3123..3123 + 3 * 720);
        pass.draw(0..6, 523..3123);
        true
    }
}
