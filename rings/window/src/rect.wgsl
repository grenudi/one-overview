// a box with round corners, its ground and its line
struct Common { size: vec2f, pad: vec2f, tones: array<vec4f, 20> }
@group(0) @binding(0) var<uniform> common_: Common;
struct Out {
  @builtin(position) at: vec4f,
  @location(0) @interpolate(flat) place: vec4f,
  @location(1) @interpolate(flat) round: vec2f,
  @location(2) @interpolate(flat) fill: vec4f,
  @location(3) @interpolate(flat) line: vec4f,
}
@vertex fn vs(@builtin(vertex_index) n: u32, @location(0) place: vec4f, @location(1) round: vec4f, @location(2) fill: vec4f, @location(3) line: vec4f) -> Out {
  let c = vec2f(f32(n & 1u), f32(n >> 1u));
  let more = round.y * 0.5 + 1.0;
  let q = place.xy - more + c * (place.zw + 2.0 * more);
  var o: Out;
  o.at = vec4f(q.x / common_.size.x * 2.0 - 1.0, 1.0 - q.y / common_.size.y * 2.0, 0.0, 1.0);
  o.place = vec4f(place.xy + place.zw * 0.5, place.zw * 0.5); o.round = round.xy; o.fill = fill; o.line = line;
  return o;
}
@fragment fn fs(o: Out) -> @location(0) vec4f {
  let r = min(o.round.x, min(o.place.z, o.place.w));
  let q = abs(o.at.xy - o.place.xy) - o.place.zw + r;
  let d = length(max(q, vec2f(0.0))) + min(max(q.x, q.y), 0.0) - r;
  let ground = clamp(0.5 - d, 0.0, 1.0) * o.fill.a;
  let h = o.round.y * 0.5;
  let line = (clamp(h - d + 0.5, 0.0, 1.0) - clamp(-h - d + 0.5, 0.0, 1.0)) * o.line.a;
  return vec4f(o.fill.rgb * ground * (1.0 - line) + o.line.rgb * line, ground * (1.0 - line) + line);
}
