// a letter: each edge gives the part of the pixel to its right, their sum is what the letter covers
struct Common { size: vec2f, pad: vec2f, tones: array<vec4f, 20> }
@group(0) @binding(0) var<uniform> common_: Common;
@group(0) @binding(3) var edges: texture_2d<f32>;
struct Out {
  @builtin(position) at: vec4f,
  @location(0) @interpolate(flat) place: vec4f,
  @location(1) @interpolate(flat) edge: vec2u,
  @location(2) @interpolate(flat) paint: vec4f,
}
// place: where it stands, its height, first edge; box; paint; past the last edge
@vertex fn vs(@builtin(vertex_index) n: u32, @location(0) place: vec4f, @location(1) bounds: vec4f, @location(2) paint: vec4f, @location(3) more: vec4f) -> Out {
  let c = vec2f(f32(n & 1u), f32(n >> 1u));
  let q = place.xy + mix(bounds.xy, bounds.zw, c) * place.z + (c * 2.0 - 1.0);
  var o: Out;
  o.at = vec4f(q.x / common_.size.x * 2.0 - 1.0, 1.0 - q.y / common_.size.y * 2.0, 0.0, 1.0);
  o.place = place; o.edge = vec2u(u32(place.w), u32(more.x)); o.paint = paint;
  return o;
}
fn area(x: f32) -> f32 { let c = clamp(x, 0.0, 1.0); return c * c * 0.5 + max(x - 1.0, 0.0); }
@fragment fn fs(i: Out) -> @location(0) vec4f {
  let o = i.place.xy - i.at.xy + 0.5;
  let wide_ = textureDimensions(edges).x;
  var sum = 0.0;
  for (var n = i.edge.x; n < i.edge.y; n++) {
    let e = textureLoad(edges, vec2u(n % wide_, n / wide_), 0) * i.place.z;
    let a = o + e.xy;
    let b = o + e.zw;
    let y = clamp(vec2f(a.y, b.y), vec2f(0.0), vec2f(1.0));
    let high = y.y - y.x;
    if (high == 0.0) { continue; }
    let lean = (b.x - a.x) / (b.y - a.y);
    let x = a.x + (y - a.y) * lean;
    let wide = x.y - x.x;
    var left = clamp((x.x + x.y) * 0.5, 0.0, 1.0);
    if (abs(wide) > 1e-3) { left = (area(x.y) - area(x.x)) / wide; }
    sum += high * (1.0 - left);
  }
  return vec4f(i.paint.rgb, 1.0) * i.paint.a * min(1.0, abs(sum));
}
