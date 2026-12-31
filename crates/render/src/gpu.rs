use crate::atlas::{Atlas, LAYER, Sprite};
use bytemuck::{Pod, Zeroable};
use wgpu::*;

/// One textured quad. `color` multiplies the (premultiplied) texel; alpha 0 with a colour adds light.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Quad {
    pub(crate) origin: [f32; 2],
    pub(crate) axes: [f32; 4],
    pub(crate) uv: [f32; 4],
    pub(crate) color: [f32; 4],
    pub(crate) layer: u32,
}

/// Placement of a sprite: position, scale, rotation in degrees, and a horizontal squash (for turning cards over).
#[derive(Clone, Copy, Debug)]
pub struct Tf { pub x: f32, pub y: f32, pub s: f32, pub r: f32, pub squash: f32 }
impl Tf {
    pub fn at(x: f32, y: f32) -> Self { Tf { x, y, s: 1.0, r: 0.0, squash: 1.0 } }
    pub fn scale(mut self, s: f32) -> Self { self.s = s; self }
    pub fn rot(mut self, r: f32) -> Self { self.r = r; self }
    pub fn squash(mut self, k: f32) -> Self { self.squash = k; self }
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
            let (x, w) = (x * t.squash, w * t.squash);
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

    /// Stretch the middle of a plain sprite over a rectangle.
    pub fn rect(&mut self, plain: &Sprite, [x, y, w, h]: [f32; 4], color: [f32; 4]) { self.fill(plain, [x, y], [w, 0.0, 0.0, h], color) }

    pub fn line(&mut self, plain: &Sprite, a: (f32, f32), b: (f32, f32), width: f32, color: [f32; 4]) {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let k = width / dx.hypot(dy).max(1e-3);
        let (nx, ny) = (-dy * k, dx * k);
        self.fill(plain, [a.0 - nx / 2.0, a.1 - ny / 2.0], [dx, dy, nx, ny], color);
    }

    /// Move the quads from index `from` on.
    pub fn shift(&mut self, from: usize, dx: f32, dy: f32) {
        for q in &mut self.quads[from..] { q.origin = [q.origin[0] + dx, q.origin[1] + dy] }
    }

    /// Cut the upright quads from index `from` on to a rectangle.
    pub fn clip(&mut self, from: usize, [x, y, w, h]: [f32; 4]) {
        for q in &mut self.quads[from..] {
            let mut cut = |axis: usize, lo: f32, hi: f32| {
                let (at, len) = (q.origin[axis], q.axes[axis * 3]);
                let (a, b) = (at.max(lo), (at + len).min(hi).max(at.max(lo)));
                if len <= 0.0 || (a <= at && b >= at + len) { return }
                q.uv[axis] += q.uv[axis + 2] * (a - at) / len;
                q.uv[axis + 2] *= (b - a) / len;
                (q.origin[axis], q.axes[axis * 3]) = (a, b - a);
            };
            cut(0, x, x + w);
            cut(1, y, y + h);
        }
        let mut i = 0;
        self.quads.retain(|q| { i += 1; i <= from || (q.axes[0] * q.axes[3] != 0.0) || q.axes[1] != 0.0 });
    }

    fn fill(&mut self, plain: &Sprite, origin: [f32; 2], axes: [f32; 4], color: [f32; 4]) {
        let Some(k) = plain.tiles.first() else { return };
        let [x, y, w, h] = k.px.map(|v| v as f32 / LAYER as f32);
        self.quads.push(Quad { origin, axes, uv: [x + w / 2.0, y + h / 2.0, 0.0, 0.0], color, layer: k.layer });
    }
}

pub struct Gpu {
    instance: Instance,
    /// None while the app is in the background and its window is gone.
    surface: Option<Surface<'static>>,
    device: Device,
    queue: Queue,
    config: SurfaceConfiguration,
    pipeline: RenderPipeline,
    view: Buffer,
    bind: Option<BindGroup>,
    tex: Option<Texture>,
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
        Ok(Gpu { instance, surface: Some(surface), device, queue, config, pipeline, view, bind: None, tex: None, quads, cap, adapter: format!("{} ({:?})", info.name, info.backend) })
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
        if let Some(s) = &self.surface { s.configure(&self.device, &self.config) }
    }

    /// Let go of the window (Android destroys it whenever the app goes to the background). Pictures are kept.
    pub fn detach(&mut self) {
        self.surface = None;
        let _ = self.device.poll(PollType::wait_indefinitely());
    }

    /// Go on in a new window.
    /// # Safety
    /// The window behind `target` must stay valid until `detach` or until this is dropped.
    pub unsafe fn attach(&mut self, target: SurfaceTargetUnsafe, w: u32, h: u32) -> bool {
        self.surface = None;
        let Ok(s) = (unsafe { self.instance.create_surface_unsafe(target) }) else { return false };
        self.surface = Some(s);
        self.resize(w, h);
        true
    }

    /// Upload the sprites added to the atlas since the last call. The texture grows when the atlas does.
    pub fn upload(&mut self, atlas: &mut Atlas) {
        if atlas.pending.is_empty() { return }
        // WebGL needs at least two layers to treat a texture as an array
        let layers = atlas.layer_count().max(2);
        let have = self.tex.as_ref().map_or(0, |t| t.depth_or_array_layers());
        if layers > have { self.grow(layers, have) }
        let tex = self.tex.as_ref().expect("just made");
        for t in atlas.pending.drain(..) {
            self.queue.write_texture(
                TexelCopyTextureInfo { texture: tex, mip_level: 0, origin: Origin3d { x: t.px[0], y: t.px[1], z: t.layer }, aspect: TextureAspect::All },
                &t.data,
                TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(t.px[2] * 4), rows_per_image: None },
                Extent3d { width: t.px[2], height: t.px[3], depth_or_array_layers: 1 },
            );
        }
    }

    fn grow(&mut self, layers: u32, have: u32) {
        let size = |n| Extent3d { width: LAYER, height: LAYER, depth_or_array_layers: n };
        let tex = self.device.create_texture(&TextureDescriptor {
            label: Some("atlas"), size: size(layers),
            mip_level_count: 1, sample_count: 1, dimension: TextureDimension::D2,
            format: TextureFormat::Rgba8Unorm,
            usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST | TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        if let Some(old) = &self.tex {
            let mut enc = self.device.create_command_encoder(&Default::default());
            enc.copy_texture_to_texture(old.as_image_copy(), tex.as_image_copy(), size(have));
            self.queue.submit([enc.finish()]);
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
        self.tex = Some(tex);
    }

    /// Give the texture memory back before starting over with an empty atlas.
    pub fn forget(&mut self) { (self.tex, self.bind) = (None, None) }

    /// Wait for the next image to draw into. None if the surface is not showable right now.
    /// Kept apart from `render` so input can be read after the wait, and so the wait is not counted as CPU work.
    pub fn acquire(&mut self) -> Option<SurfaceTexture> {
        let surface = self.surface.as_ref()?;
        match surface.get_current_texture() {
            CurrentSurfaceTexture::Success(t) | CurrentSurfaceTexture::Suboptimal(t) => Some(t),
            CurrentSurfaceTexture::Timeout | CurrentSurfaceTexture::Occluded => None,
            _ => {
                surface.configure(&self.device, &self.config);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 잘린_그림은_남은_만큼의_무늬만_보인다() {
        let q = Quad { origin: [0.0, 0.0], axes: [10.0, 0.0, 0.0, 20.0], uv: [0.0, 0.0, 1.0, 1.0], color: [1.0; 4], layer: 0 };
        let mut f = Frame { quads: vec![q, q, Quad { origin: [50.0, 0.0], ..q }] };
        f.clip(1, [5.0, 5.0, 100.0, 10.0]);
        assert_eq!(f.quads[0].axes, q.axes, "앞에 그린 것은 그대로");
        assert_eq!((f.quads[1].origin, f.quads[1].axes), ([5.0, 5.0], [5.0, 0.0, 0.0, 10.0]));
        assert_eq!(f.quads[1].uv, [0.5, 0.25, 0.5, 0.5]);
        f.clip(1, [0.0, 0.0, 20.0, 20.0]);
        assert_eq!(f.quads.len(), 2, "밖에 있는 것은 사라진다");
    }
}
