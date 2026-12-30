struct View { size: vec2f, pad: vec2f }
@group(0) @binding(0) var<uniform> view: View;
@group(0) @binding(1) var tex: texture_2d_array<f32>;
@group(0) @binding(2) var smp: sampler;

struct Out {
  @builtin(position) pos: vec4f,
  @location(0) uv: vec2f,
  @location(1) color: vec4f,
  @location(2) @interpolate(flat) layer: u32,
}

@vertex fn vs(
  @builtin(vertex_index) i: u32,
  @location(0) origin: vec2f, @location(1) axes: vec4f, @location(2) uv: vec4f,
  @location(3) color: vec4f, @location(4) layer: u32,
) -> Out {
  let c = vec2f(f32(i & 1u), f32(i >> 1u));
  let p = origin + axes.xy * c.x + axes.zw * c.y;
  var o: Out;
  o.pos = vec4f(p.x / view.size.x * 2.0 - 1.0, 1.0 - p.y / view.size.y * 2.0, 0.0, 1.0);
  o.uv = uv.xy + uv.zw * c;
  o.color = color;
  o.layer = layer;
  return o;
}

@fragment fn fs(v: Out) -> @location(0) vec4f {
  return textureSample(tex, smp, v.uv, v.layer) * v.color;
}
