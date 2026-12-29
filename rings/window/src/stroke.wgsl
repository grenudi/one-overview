// a straight line with square ends
struct Common { size: vec2f, pad: vec2f, tones: array<vec4f, 20> }
@group(0) @binding(0) var<uniform> common_: Common;
struct Out {
  @builtin(position) at: vec4f,
  @location(0) @interpolate(flat) line: vec4f,
  @location(1) @interpolate(flat) paint: vec4f,
  @location(2) @interpolate(flat) thick: f32,
}
@vertex fn vs(@builtin(vertex_index) n: u32, @location(0) line: vec4f, @location(1) paint: vec4f, @location(2) more: vec4f) -> Out {
  let c = vec2f(f32(n & 1u), f32(n >> 1u)) * 2.0 - 1.0;
  let d = normalize(line.zw - line.xy);
  let half = more.x * 0.5 + 1.0;
  let q = select(line.xy, line.zw, c.x > 0.0) + d * c.x + vec2f(-d.y, d.x) * c.y * half;
  var o: Out;
  o.at = vec4f(q.x / common_.size.x * 2.0 - 1.0, 1.0 - q.y / common_.size.y * 2.0, 0.0, 1.0);
  o.line = line; o.paint = paint; o.thick = more.x;
  return o;
}
@fragment fn fs(o: Out) -> @location(0) vec4f {
  let d = normalize(o.line.zw - o.line.xy);
  let p = o.at.xy - o.line.xy;
  let h = o.thick * 0.5;
  let s = p.x * d.y - p.y * d.x;
  let a = dot(p, d);
  let cover = (clamp(h - s + 0.5, 0.0, 1.0) - clamp(-h - s + 0.5, 0.0, 1.0)) * (clamp(length(o.line.zw - o.line.xy) - a + 0.5, 0.0, 1.0) - clamp(0.5 - a, 0.0, 1.0));
  return vec4f(o.paint.rgb, 1.0) * o.paint.a * cover;
}
