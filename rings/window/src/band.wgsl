// A link is cut along its way into pieces: straight or one arc. Each pixel belongs to the piece between whose two cross lines its middle
// lies, so two pieces meet without a seam and without being painted twice. All edges are asked by arithmetic, in pixels.
struct Common { size: vec2f, pad: vec2f, tones: array<vec4f, 20> }
@group(0) @binding(0) var<uniform> common_: Common;
@group(0) @binding(3) var edges: texture_2d<f32>; // first by digit its first edge and the end; then the edges of digits, from point to point, ten high

struct Piece {
  @location(0) start: vec4f,   // place, direction
  @location(1) end: vec4f,
  @location(2) round: vec4f,   // centre; radius, below 0 when it turns the other way, 0 when straight; length
  @location(3) width: vec4f,   // width at both ends; how pale at both ends, in tones
  @location(4) cut_a: vec4f,   // a gap's edge: normal and distance; and alpha
  @location(5) cut_b: vec4f,   // the other; and layer * 16 + glyph
  @location(6) digit: vec4f,   // middle, and the direction of the writing times its size
}
struct Out {
  @builtin(position) at: vec4f,
  @location(0) @interpolate(flat) start: vec4f,
  @location(1) @interpolate(flat) end: vec4f,
  @location(2) @interpolate(flat) round: vec4f,
  @location(3) @interpolate(flat) width: vec4f,
  @location(4) @interpolate(flat) cut_a: vec4f,
  @location(5) @interpolate(flat) cut_b: vec4f,
  @location(6) @interpolate(flat) digit: vec4f,
}

@vertex fn vs(@builtin(vertex_index) n: u32, p: Piece) -> Out {
  let step = f32(n / 2u) / 3.0;
  let side = select(-1.0, 1.0, (n & 1u) == 1u);
  let half = max(p.width.x, p.width.y) * 0.5 + 1.0;
  let past = select(0.0, -0.75, n < 2u) + select(0.0, 0.75, n > 5u);
  var q: vec2f;
  if (p.round.z == 0.0) {
    let d = p.start.zw;
    q = p.start.xy + d * (p.round.w * step + past) + vec2f(-d.y, d.x) * side * half;
  } else {
    let r = abs(p.round.z);
    let w = sign(p.round.z);
    let turn = w * p.round.w / r;
    let c = cos(turn * step);
    let s = sin(turn * step);
    let u = (p.start.xy - p.round.xy) / r;
    let out = vec2f(u.x * c - u.y * s, u.x * s + u.y * c);
    let l = select(max(0.0, r - half), (r + half) / cos(turn / 6.0), side > 0.0);
    q = p.round.xy + out * l + vec2f(-out.y, out.x) * w * past;
  }
  var o: Out;
  o.at = vec4f(q.x / common_.size.x * 2.0 - 1.0, 1.0 - q.y / common_.size.y * 2.0, 0.0, 1.0);
  o.start = p.start; o.end = p.end; o.round = p.round; o.width = p.width; o.cut_a = p.cut_a; o.cut_b = p.cut_b; o.digit = p.digit;
  return o;
}

// the sum of clamp(x, 0, 1) up to x
fn area(x: f32) -> f32 { let c = clamp(x, 0.0, 1.0); return c * c * 0.5 + max(x - 1.0, 0.0); }

fn outline(n: u32) -> vec4f { let wide = textureDimensions(edges).x; return textureLoad(edges, vec2u(n % wide, n / wide), 0); }
// how much of the pixel around p the digit covers, exactly: each edge gives the part of the pixel to its right
fn digit(g: u32, m: vec4f, p: vec2f) -> f32 {
  let o = m.xy - p + 0.5;
  let far = length(m.zw) * 6.5 + 1.0;
  if (abs(o.x) > far || abs(o.y) > far) { return 0.0; }
  var sum = 0.0;
  let range = vec2u(outline(g).xy);
  for (var i = range.x; i < range.y; i++) {
    let e = outline(i);
    let a = o + vec2f(e.x * m.z - e.y * m.w, e.x * m.w + e.y * m.z);
    let b = o + vec2f(e.z * m.z - e.w * m.w, e.z * m.w + e.w * m.z);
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
  return min(1.0, abs(sum));
}

@fragment fn fs(o: Out) -> @location(0) vec4f {
  let p = o.at.xy;
  if (dot(p - o.start.xy, o.start.zw) < 0.0 || dot(p - o.end.xy, o.end.zw) >= 0.0) { discard; }
  var side: f32; var along: f32;
  if (o.round.z == 0.0) {
    let d = p - o.start.xy;
    side = d.x * o.start.w - d.y * o.start.z;
    along = dot(d, o.start.zw) / o.round.w;
  } else {
    let r = abs(o.round.z);
    let u = p - o.round.xy;
    let v = o.start.xy - o.round.xy;
    side = length(u) - r;
    along = abs(atan2(v.x * u.y - v.y * u.x, dot(u, v))) * r / o.round.w;
  }
  along = clamp(along, 0.0, 1.0);
  let half = mix(o.width.x, o.width.y, along) * 0.5;
  var cover = clamp(half - side + 0.5, 0.0, 1.0) - clamp(-half - side + 0.5, 0.0, 1.0);
  cover *= clamp(dot(p, o.cut_a.xy) + o.cut_a.z + 0.5, 0.0, 1.0) * clamp(dot(p, o.cut_b.xy) + o.cut_b.z + 0.5, 0.0, 1.0);
  if (cover <= 0.0) { discard; }
  let what = u32(o.cut_b.w);
  let g = what & 15u;
  if (g < 11u) { cover *= 1.0 - digit(g, o.digit, p); }
  let tone = u32(clamp(ceil(mix(o.width.z, o.width.w, along) - 1e-4), 0.0, 4.0));
  let c = common_.tones[(what >> 4u) * 5u + tone];
  return vec4f(c.rgb, 1.0) * cover * o.cut_a.w;
}
