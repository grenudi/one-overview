//! Everything that touches the graphics card. It gets sheets and links and lays them on each other in the order they come.

use crate::band::{DIGITS, Pieces};
use crate::colour::Palette;
use crate::font::Fonts;
use rings::scene::{Link, Sheet};
use std::ops::Range;

pub struct Card {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub adapter: wgpu::Adapter,
}

pub fn instance(gl: bool, display: Option<Box<dyn wgpu::wgt::WgpuHasDisplayHandle>>) -> wgpu::Instance {
    let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
    desc.display = display;
    desc.backends = if gl { wgpu::Backends::GL } else { wgpu::Backends::VULKAN };
    // wgpu's own check of indirect draws cannot be built on the OpenGL 3.3 there is on older cards, and the device is then lost; nobody here
    // draws indirectly
    desc.flags.remove(wgpu::InstanceFlags::VALIDATION_INDIRECT_CALL);
    wgpu::Instance::new(desc)
}

impl Card {
    pub fn new(instance: &wgpu::Instance, surface: Option<&wgpu::Surface>) -> Result<Card, String> {
        let wish = wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: surface,
            ..Default::default()
        };
        let adapter = pollster::block_on(instance.request_adapter(&wish)).map_err(|e| e.to_string())?;
        let (device, queue) = pollster::block_on(
            adapter.request_device(&wgpu::DeviceDescriptor { required_limits: adapter.limits(), ..Default::default() }),
        )
        .map_err(|e| e.to_string())?;
        Ok(Card { device, queue, adapter })
    }
    pub fn name(&self) -> String {
        let i = self.adapter.get_info();
        format!("{} by {:?}", i.name, i.backend)
    }
}

pub enum Part<'a> {
    Sheet(&'a Sheet<'a>),
    Links(&'a [Link<'a>]),
}
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Block,
    Stroke,
    Letter,
    Band,
}
const KINDS: [Kind; 4] = [Kind::Block, Kind::Stroke, Kind::Letter, Kind::Band];
impl Kind {
    /// How many times four numbers one thing has, and how many corners.
    fn size(self) -> (u32, u32) {
        match self {
            Kind::Block | Kind::Letter => (4, 4),
            Kind::Stroke => (3, 4),
            Kind::Band => (7, 8),
        }
    }
    fn shader(self) -> &'static str {
        match self {
            Kind::Block => include_str!("rect.wgsl"),
            Kind::Stroke => include_str!("stroke.wgsl"),
            Kind::Letter => include_str!("letter.wgsl"),
            Kind::Band => include_str!("band.wgsl"),
        }
    }
}

pub struct Brush {
    group: wgpu::BindGroup,
    common: wgpu::Buffer,
    pipelines: [wgpu::RenderPipeline; 4],
    buffers: [wgpu::Buffer; 4],
    /// Where the letters' edges begin among the outlines.
    letters: u32,
    rows: [Vec<[f32; 4]>; 3],
    pieces: Pieces,
    order: Vec<(Kind, Range<u32>)>,
}

/// The outlines' texture is so many edges wide.
const WIDE: u32 = 1024;

impl Brush {
    pub fn new(card: &Card, format: wgpu::TextureFormat, fonts: &Fonts) -> Brush {
        let d = &card.device;
        let buffer = |size: u64, usage| {
            d.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size,
                usage: usage | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        // one texture for all outlines: by digit its first edge and the end, then the digits' edges, then the letters'. Uniform arrays of them
        // read as nothing on OpenGL here.
        let mut edges = vec![[0.0f32; 4]; DIGITS.len()];
        for (n, g) in DIGITS.iter().enumerate() {
            edges[n][0] = edges.len() as f32;
            for ring in g {
                edges.extend(
                    (0..ring.len()).map(|n| (ring[n], ring[(n + 1) % ring.len()])).map(|(a, b)| [a[0], a[1], b[0], b[1]]),
                );
            }
            edges[n][1] = edges.len() as f32;
        }
        let letters = edges.len() as u32;
        edges.extend(&fonts.edges);
        let common = buffer(21 * 16, wgpu::BufferUsages::UNIFORM);

        let size = wgpu::Extent3d { width: WIDE, height: (edges.len() as u32).div_ceil(WIDE), depth_or_array_layers: 1 };
        edges.resize((size.width * size.height) as usize, [0.0; 4]);
        let outlines = d.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba32Float,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        card.queue.write_texture(
            outlines.as_image_copy(),
            bytemuck::cast_slice(&edges),
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(WIDE * 16), rows_per_image: None },
            size,
        );
        let outlines = outlines.create_view(&Default::default());

        let entry = |binding, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty,
            count: None,
        };
        let uniform =
            wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None };
        let texture = wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: false },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        };
        let layout = d.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[entry(0, uniform), entry(3, texture)],
        });
        let bound = |binding, resource| wgpu::BindGroupEntry { binding, resource };
        let entries = [bound(0, common.as_entire_binding()), bound(3, wgpu::BindingResource::TextureView(&outlines))];
        let group = d.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &layout, entries: &entries });
        let layout = d.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipelines = KINDS.map(|kind| {
            let module = d.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: None,
                source: wgpu::ShaderSource::Wgsl(kind.shader().into()),
            });
            let count = kind.size().0;
            let attributes: Vec<_> = (0..count)
                .map(|i| wgpu::VertexAttribute {
                    format: wgpu::VertexFormat::Float32x4,
                    offset: u64::from(i) * 16,
                    shader_location: i,
                })
                .collect();
            let buffers = [Some(wgpu::VertexBufferLayout {
                array_stride: u64::from(count) * 16,
                step_mode: wgpu::VertexStepMode::Instance,
                attributes: &attributes,
            })];
            let targets = [Some(wgpu::ColorTargetState {
                format,
                blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                write_mask: wgpu::ColorWrites::ALL,
            })];
            d.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: None,
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &module,
                    entry_point: Some("vs"),
                    compilation_options: Default::default(),
                    buffers: &buffers,
                },
                primitive: wgpu::PrimitiveState { topology: wgpu::PrimitiveTopology::TriangleStrip, ..Default::default() },
                depth_stencil: None,
                multisample: Default::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some("fs"),
                    compilation_options: Default::default(),
                    targets: &targets,
                }),
                multiview_mask: None,
                cache: None,
            })
        });
        let buffers = [1 << 16, 1 << 14, 1 << 17, 1 << 20].map(|size| buffer(size, wgpu::BufferUsages::VERTEX));
        Brush { group, common, pipelines, buffers, letters, rows: Default::default(), pieces: Pieces::default(), order: vec![] }
    }

    /// From the scene to rows of numbers; no word to the card yet.
    pub fn build(&mut self, palette: &Palette, fonts: &Fonts, parts: &[Part]) {
        self.rows.iter_mut().for_each(Vec::clear);
        self.pieces.out.clear();
        self.order.clear();
        for part in parts {
            let before = self.counts();
            match part {
                Part::Sheet(s) => self.sheet(s, palette, fonts),
                Part::Links(l) => l.iter().for_each(|l| self.pieces.link(l)),
            }
            let after = self.counts();
            self.order.extend((0..4).filter(|&i| after[i] > before[i]).map(|i| (KINDS[i], before[i]..after[i])));
        }
    }
    fn counts(&self) -> [u32; 4] {
        let of = |n: usize| self.rows[n].len() as u32 / KINDS[n].size().0;
        [of(0), of(1), of(2), self.pieces.out.len() as u32]
    }
    fn sheet(&mut self, s: &Sheet, palette: &Palette, fonts: &Fonts) {
        let first = self.letters;
        let [blocks, strokes, letters] = &mut self.rows;
        for b in &s.blocks {
            let r = [b.at.x, b.at.y, b.at.w, b.at.h].map(|v| v as f32);
            blocks.extend([r, [b.round as f32, b.thick as f32, 0.0, 0.0], palette.of(b.fill), palette.of(b.line)]);
        }
        for l in &s.strokes {
            strokes.extend([
                [l.from[0], l.from[1], l.to[0], l.to[1]].map(|v| v as f32),
                palette.of(l.paint),
                [l.thick as f32, 0.0, 0.0, 0.0],
            ]);
        }
        for w in &s.words {
            let high = w.high as f32;
            let mut x = w.at[0] as f32 - fonts.wide(w.bold, &w.text) * high / 2.0;
            for c in w.text.chars() {
                let l = fonts.letter(w.bold, c);
                if l.edges[1] > l.edges[0] {
                    let [from, to] = l.edges.map(|e| (first + e) as f32);
                    letters.extend([[x, w.at[1] as f32, high, from], l.bounds, palette.of(w.paint), [to, 0.0, 0.0, 0.0]]);
                }
                x += l.wide * high;
            }
        }
    }

    /// Hands it all to the card.
    pub fn draw(&mut self, card: &Card, view: &wgpu::TextureView, size: [u32; 2], palette: &Palette) {
        let mut common = vec![[size[0] as f32, size[1] as f32, 0.0, 0.0]];
        common.extend(palette.tones());
        card.queue.write_buffer(&self.common, 0, bytemuck::cast_slice(&common));
        let rows: [&[u8]; 4] = [
            bytemuck::cast_slice(&self.rows[0]),
            bytemuck::cast_slice(&self.rows[1]),
            bytemuck::cast_slice(&self.rows[2]),
            bytemuck::cast_slice(&self.pieces.out),
        ];
        for (buffer, bytes) in self.buffers.iter_mut().zip(rows) {
            if bytes.len() as u64 > buffer.size() {
                let size = (bytes.len() as u64 * 3 / 2).next_multiple_of(4);
                *buffer = card.device.create_buffer(&wgpu::BufferDescriptor {
                    label: None,
                    size,
                    usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
            }
            card.queue.write_buffer(buffer, 0, bytes);
        }
        let mut e = card.device.create_command_encoder(&Default::default());
        {
            let [r, g, b] = palette.paper.map(f64::from);
            let ops =
                wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color { r, g, b, a: 1.0 }), store: wgpu::StoreOp::Store };
            let mut pass = e.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops,
                })],
                ..Default::default()
            });
            pass.set_bind_group(0, &self.group, &[]);
            for (kind, range) in &self.order {
                let i = *kind as usize;
                pass.set_pipeline(&self.pipelines[i]);
                pass.set_vertex_buffer(0, self.buffers[i].slice(..));
                pass.draw(0..kind.size().1, range.clone());
            }
        }
        card.queue.submit([e.finish()]);
    }
}

/// Where a picture is drawn when there is no window.
pub struct Canvas {
    texture: wgpu::Texture,
    pub view: wgpu::TextureView,
    pub size: [u32; 2],
}
pub const PLAIN: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
impl Canvas {
    pub fn new(card: &Card, size: [u32; 2]) -> Canvas {
        let texture = card.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d { width: size[0], height: size[1], depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: PLAIN,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        Canvas { view: texture.create_view(&Default::default()), texture, size }
    }
    pub fn write(&self, card: &Card, path: &str) -> Result<(), String> {
        let [w, h] = self.size;
        let row = (w * 4).next_multiple_of(256);
        let out = card.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: u64::from(row * h),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut e = card.device.create_command_encoder(&Default::default());
        e.copy_texture_to_buffer(
            self.texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &out,
                layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None },
            },
            self.texture.size(),
        );
        card.queue.submit([e.finish()]);
        out.map_async(wgpu::MapMode::Read, .., |r| r.expect("the picture can be read"));
        card.device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| e.to_string())?;
        let pixels: Vec<u8> = out
            .get_mapped_range(..)
            .map_err(|e| format!("{e:?}"))?
            .chunks_exact(row as usize)
            .flat_map(|r| r[..w as usize * 4].to_vec())
            .collect();
        let file = std::fs::File::create(path).map_err(|e| format!("{path}: {e}"))?;
        let mut png = png::Encoder::new(std::io::BufWriter::new(file), w, h);
        png.set_color(png::ColorType::Rgba);
        png.set_depth(png::BitDepth::Eight);
        png.write_header().and_then(|mut p| p.write_image_data(&pixels)).map_err(|e| e.to_string())
    }
}
