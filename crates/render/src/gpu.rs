use crate::atlas::{Atlas, LAYER, Sprite};
use bytemuck::{Pod, Zeroable};
use wgpu::*;

/// One textured quad. `color` multiplies the (premultiplied) texel; alpha 0 with a colour adds light.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Quad {
    origin: [f32; 2],
    axes: [f32; 4],
    uv: [f32; 4],
    color: [f32; 4],
    layer: u32,
}

/// Placement of a sprite: position, scale, rotation in degrees.
#[derive(Clone, Copy)]
pub struct Tf { pub x: f32, pub y: f32, pub s: f32, pub r: f32 }
impl Tf {
    pub fn at(x: f32, y: f32) -> Self { Tf { x, y, s: 1.0, r: 0.0 } }
    pub fn scale(mut self, s: f32) -> Self { self.s = s; self }
    pub fn rot(mut self, r: f32) -> Self { self.r = r; self }
    /// A point given in this sprite's own units.
    pub fn point(&self, x: f32, y: f32) -> (f32, f32) {
        let (sn, cs) = self.r.to_radians().sin_cos();
        (self.x + (x * cs - y * sn) * self.s, self.y + (x * sn + y * cs) * self.s)
    }
}

/// The quads of one frame, back to front. Reused between frames, so drawing allocates nothing.
#[derive(Default)]
pub struct Frame { pub quads: Vec<Quad> }
impl Frame {
    pub fn draw(&mut self, sp: &Sprite, t: Tf, opacity: f32) { self.tint(sp, t, [opacity; 4]) }
    pub fn glow(&mut self, sp: &Sprite, t: Tf, [r, g, b]: [f32; 3], k: f32) { self.tint(sp, t, [r * k, g * k, b * k, 0.0]) }
    pub fn tint(&mut self, sp: &Sprite, t: Tf, color: [f32; 4]) {
        let (sn, cs) = t.r.to_radians().sin_cos();
        let (sn, cs) = (sn * t.s, cs * t.s);
        for k in &sp.tiles {
            let [x, y, w, h] = k.rect;
            let p = k.px.map(|v| v as f32 / LAYER as f32);
            self.quads.push(Quad {
                origin: [t.x + x * cs - y * sn, t.y + x * sn + y * cs],
                axes: [w * cs, w * sn, -h * sn, h * cs],
                uv: p,
                color,
                layer: k.layer,
            });
        }
    }
}

pub struct Gpu {
    surface: Surface<'static>,
    device: Device,
    queue: Queue,
    config: SurfaceConfiguration,
    pipeline: RenderPipeline,
    view: Buffer,
    bind: Option<BindGroup>,
    quads: Buffer,
    cap: usize,
    pub adapter: String,
}

impl Gpu {
    pub async fn new(instance: Instance, surface: Surface<'static>, w: u32, h: u32) -> Result<Self, String> {
        let adapter = instance
            .request_adapter(&RequestAdapterOptions {
                power_preference: PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                ..Default::default()
            })
            .await
            .map_err(|e| e.to_string())?;
        let info = adapter.get_info();
        let (device, queue) = adapter
            .request_device(&DeviceDescriptor {
                required_limits: Limits::downlevel_webgl2_defaults().using_resolution(adapter.limits()),
                ..Default::default()
            })
            .await
            .map_err(|e| e.to_string())?;
        let mut config = surface.get_default_config(&adapter, w.max(1), h.max(1)).ok_or("surface not supported")?;
        // blend in sRGB space, as CSS and Skia do, so the art looks as it did in 1.x
        config.format = config.format.remove_srgb_suffix();
        config.present_mode = PresentMode::AutoVsync;
        config.desired_maximum_frame_latency = 2;
        surface.configure(&device, &config);

        let module = device.create_shader_module(include_wgsl!("shader.wgsl"));
        let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("quads"),
            layout: None,
            vertex: VertexState {
                module: &module,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[Some(VertexBufferLayout {
                    array_stride: size_of::<Quad>() as u64,
                    step_mode: VertexStepMode::Instance,
                    attributes: &vertex_attr_array![0 => Float32x2, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4, 4 => Uint32],
                })],
            },
            primitive: PrimitiveState { topology: PrimitiveTopology::TriangleStrip, ..Default::default() },
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(FragmentState {
                module: &module,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(ColorTargetState {
                    format: config.format,
                    blend: Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let view = device.create_buffer(&BufferDescriptor {
            label: None, size: 16, usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST, mapped_at_creation: false,
        });
        let cap = 2048;
        let quads = Self::quad_buffer(&device, cap);
        Ok(Gpu { surface, device, queue, config, pipeline, view, bind: None, quads, cap, adapter: format!("{} ({:?})", info.name, info.backend) })
    }

    fn quad_buffer(d: &Device, cap: usize) -> Buffer {
        d.create_buffer(&BufferDescriptor {
            label: Some("quads"), size: (cap * size_of::<Quad>()) as u64,
            usage: BufferUsages::VERTEX | BufferUsages::COPY_DST, mapped_at_creation: false,
        })
    }

    pub fn resize(&mut self, w: u32, h: u32) {
        let max = self.device.limits().max_texture_dimension_2d;
        self.config.width = w.clamp(1, max);
        self.config.height = h.clamp(1, max);
        self.surface.configure(&self.device, &self.config);
    }

    /// Swap in a new surface (Android destroys it whenever the app goes to the background).
    pub fn set_surface(&mut self, surface: Surface<'static>, w: u32, h: u32) {
        self.surface = surface;
        self.resize(w, h);
    }

    /// Create the array texture and upload every baked sprite.
    pub fn upload(&mut self, atlas: &mut Atlas) {
        // WebGL needs at least two layers to treat a texture as an array
        let layers = atlas.layer_count().max(2);
        let tex = self.device.create_texture(&TextureDescriptor {
            label: Some("atlas"),
            size: Extent3d { width: LAYER, height: LAYER, depth_or_array_layers: layers },
            mip_level_count: 1, sample_count: 1, dimension: TextureDimension::D2,
            format: TextureFormat::Rgba8Unorm,
            usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        for (t, data) in atlas.pending.drain(..) {
            self.queue.write_texture(
                TexelCopyTextureInfo { texture: &tex, mip_level: 0, origin: Origin3d { x: t.px[0], y: t.px[1], z: t.layer }, aspect: TextureAspect::All },
                &data,
                TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(t.px[2] * 4), rows_per_image: None },
                Extent3d { width: t.px[2], height: t.px[3], depth_or_array_layers: 1 },
            );
        }
        let tv = tex.create_view(&TextureViewDescriptor { dimension: Some(TextureViewDimension::D2Array), ..Default::default() });
        let smp = self.device.create_sampler(&SamplerDescriptor { mag_filter: FilterMode::Linear, min_filter: FilterMode::Linear, ..Default::default() });
        self.bind = Some(self.device.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &self.pipeline.get_bind_group_layout(0),
            entries: &[
                BindGroupEntry { binding: 0, resource: self.view.as_entire_binding() },
                BindGroupEntry { binding: 1, resource: BindingResource::TextureView(&tv) },
                BindGroupEntry { binding: 2, resource: BindingResource::Sampler(&smp) },
            ],
        }));
    }

    /// Wait for the next image to draw into. None if the surface is not showable right now.
    /// Kept apart from `render` so input can be read after the wait, and so the wait is not counted as CPU work.
    pub fn acquire(&mut self) -> Option<SurfaceTexture> {
        match self.surface.get_current_texture() {
            CurrentSurfaceTexture::Success(t) | CurrentSurfaceTexture::Suboptimal(t) => Some(t),
            CurrentSurfaceTexture::Timeout | CurrentSurfaceTexture::Occluded => None,
            _ => {
                self.surface.configure(&self.device, &self.config);
                None
            }
        }
    }

    /// Draw one frame. `size` is the design surface the quads are laid out on.
    pub fn render(&mut self, st: SurfaceTexture, frame: &Frame, size: (f32, f32)) {
        if frame.quads.len() > self.cap {
            self.cap = frame.quads.len().next_power_of_two();
            self.quads = Self::quad_buffer(&self.device, self.cap);
        }
        self.queue.write_buffer(&self.view, 0, bytemuck::cast_slice(&[size.0, size.1, 0.0, 0.0]));
        self.queue.write_buffer(&self.quads, 0, bytemuck::cast_slice(&frame.quads));
        let target = st.texture.create_view(&Default::default());
        let mut enc = self.device.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_render_pass(&RenderPassDescriptor {
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &target, depth_slice: None, resolve_target: None,
                    ops: Operations { load: LoadOp::Clear(Color { r: 0.05, g: 0.035, b: 0.024, a: 1.0 }), store: StoreOp::Store },
                })],
                ..Default::default()
            });
            if let Some(b) = &self.bind {
                pass.set_pipeline(&self.pipeline);
                pass.set_bind_group(0, b, &[]);
                pass.set_vertex_buffer(0, self.quads.slice(..));
                pass.draw(0..4, 0..frame.quads.len() as u32);
            }
        }
        self.queue.submit([enc.finish()]);
        self.queue.present(st);
    }
}
