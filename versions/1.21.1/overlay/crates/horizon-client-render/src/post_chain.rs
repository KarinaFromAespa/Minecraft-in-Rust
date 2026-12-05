//! Vanilla's post-effect chains (`PostChain`, `PostPass`, `EffectInstance`):
//! a `shaders/post/*.json` names internal targets and passes, each pass naming
//! a program (`shaders/program/*.json`: a vertex and a fragment shader, the
//! samplers it reads, the uniforms' defaults) that runs over the frame drawn
//! so far, before the HUD. `GameRenderer.loadEffect` builds the chain for the
//! spectated entity's effect (`checkEntityPostEffect`), `loadBlurEffect` the
//! `blur` chain for menu backgrounds (`processBlurEffect`), and the chain
//! runs when the level is drawn (`PostChain.process`).
//!
//! The JSON is read at run time from the active resource root, so a resource pack
//! can replace or add chains. So are the shaders the passes name: their GLSL
//! (`shaders/program/<path>.vsh` / `.fsh`, vanilla's or a pack's own) is translated
//! to naga by `post_glsl` and bound as vanilla binds it (`SamplerInfo`, the pass's
//! own uniform blocks, a sampler per input: a target's colour or depth, or a
//! texture the chain names). Horizon's own WGSL stand-ins (`post_chain.wgsl`) for
//! the vanilla `program/blit`, `program/blur`, `program/sobel`, `program/screenquad`
//! and `program/rotscale` vertex shaders and the `program/invert`, `program/blit`,
//! `program/bits`, `program/color_convolve`, `program/box_blur` and
//! `program/spiderclip` fragment shaders are the fallback for a pass whose GLSL is
//! missing or does not translate: 1.21.1's GLSL declares its uniforms one by one,
//! not as std140 blocks, so it does not translate, and the stand-ins run instead.
//! A chain that cannot load (an unknown program without a stand-in, a target the
//! frame has no equivalent of) fails once, and is skipped.
//!
//! Every target keeps GL's rows (row 0 is the bottom edge): the frame is flipped into
//! the chain's `main` and back, and each pass draws with clip y negated.
use serde_json::Value;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc;

/// `PostChain.MAIN_TARGET_ID`.
const MAIN: &str = "minecraft:main";
/// `PostPass`'s uniform buffers are 128 bytes.
const BLOCK_BYTES: usize = 128;
/// Our uniform buffers are bigger than the blocks they feed, so a shader that declares
/// more than vanilla writes still binds.
const UNIFORM_BYTES: u64 = 256;

/// `ResourceLocation.withDefaultNamespace` on an id read from a chain.
fn normalise(id: &str) -> String {
    if id.contains(':') {
        id.to_owned()
    } else {
        format!("minecraft:{id}")
    }
}

/// One uniform of a block (`UniformValue`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Uniform {
    Int(i32),
    IVec3([i32; 3]),
    Float(f32),
    Vec2([f32; 2]),
    Vec3([f32; 3]),
    Vec4([f32; 4]),
    Matrix([f32; 16]),
}

impl Uniform {
    /// std140 (alignment, size) in bytes: `Std140SizeCalculator`.
    fn layout(&self) -> (usize, usize) {
        match self {
            Uniform::Int(_) | Uniform::Float(_) => (4, 4),
            Uniform::Vec2(_) => (8, 8),
            Uniform::Vec3(_) | Uniform::IVec3(_) => (16, 12),
            Uniform::Vec4(_) => (16, 16),
            Uniform::Matrix(_) => (16, 64),
        }
    }

    fn write(&self, out: &mut Vec<u8>) {
        match self {
            Uniform::Int(v) => out.extend_from_slice(&v.to_le_bytes()),
            Uniform::IVec3(v) => v
                .iter()
                .for_each(|x| out.extend_from_slice(&x.to_le_bytes())),
            Uniform::Float(v) => out.extend_from_slice(&v.to_le_bytes()),
            Uniform::Vec2(v) => v
                .iter()
                .for_each(|x| out.extend_from_slice(&x.to_le_bytes())),
            Uniform::Vec3(v) => v
                .iter()
                .for_each(|x| out.extend_from_slice(&x.to_le_bytes())),
            Uniform::Vec4(v) => v
                .iter()
                .for_each(|x| out.extend_from_slice(&x.to_le_bytes())),
            Uniform::Matrix(v) => v
                .iter()
                .for_each(|x| out.extend_from_slice(&x.to_le_bytes())),
        }
    }
}

impl Uniform {
    /// A uniform from its values, by count: `PostChain.parseUniformNode` sets
    /// one to four floats (`set(float)`, `set(float, float)`, ...); a program's
    /// defaults may also carry sixteen, a `matrix4x4`.
    fn from_floats(values: &[f32]) -> Result<Self, String> {
        Ok(match values {
            [v] => Uniform::Float(*v),
            [x, y] => Uniform::Vec2([*x, *y]),
            [x, y, z] => Uniform::Vec3([*x, *y, *z]),
            [x, y, z, w] => Uniform::Vec4([*x, *y, *z, *w]),
            v if v.len() == 16 => Uniform::Matrix(values.try_into().unwrap()),
            _ => return Err(format!("a uniform of {} values", values.len())),
        })
    }
}

/// A uniform block in std140 order, as `PostPass` builds it with `Std140Builder`.
pub fn pack_block(values: &[Uniform]) -> Result<[u8; BLOCK_BYTES], String> {
    let mut bytes = Vec::new();
    for value in values {
        let (align, _) = value.layout();
        while bytes.len() % align != 0 {
            bytes.push(0);
        }
        value.write(&mut bytes);
    }
    if bytes.len() > BLOCK_BYTES {
        return Err(format!("a uniform block of {} bytes", bytes.len()));
    }
    let mut block = [0u8; BLOCK_BYTES];
    block[..bytes.len()].copy_from_slice(&bytes);
    Ok(block)
}

/// A target a resource pack's Polytone post chains declare (`Extras`): its
/// size when fixed, whether it is kept between frames, and its clear colour
/// as straight RGBA.
#[derive(Clone, Debug, PartialEq)]
pub struct InternalTarget {
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub persistent: bool,
    /// `clear_color` as straight RGBA.
    pub clear: [f32; 4],
}

/// What an input reads: a target's colour, its depth buffer (an `auxtarget`
/// whose id ends in `:depth`), or a texture (`PostChain.parsePassNode`).
#[derive(Clone, Debug, PartialEq)]
pub enum Source {
    /// A target's colour, or its depth buffer.
    Target { id: String, depth: bool },
    /// A texture, by its full resource location, at the size the chain
    /// declares for it.
    Texture { location: String, size: [u32; 2] },
}

/// One sampler of a pass: the name the program's shader declares for it
/// (`DiffuseSampler` for the pass's own input, an `auxtarget`'s name for the
/// rest), what it reads, and whether it samples linearly.
#[derive(Clone, Debug, PartialEq)]
pub struct Input {
    pub sampler: String,
    pub source: Source,
    pub bilinear: bool,
}

/// One `auxtarget` of a pass (`PostChain.parsePassNode`).
#[derive(Clone, Debug, PartialEq)]
pub struct Aux {
    /// The sampler name.
    pub name: String,
    /// The target it reads, or the texture's resource location; `:depth`
    /// stripped off, when it reads a depth buffer.
    pub id: String,
    pub depth: bool,
    /// Required when it is a texture: the size vanilla reports to the shader.
    pub width: Option<u32>,
    pub height: Option<u32>,
    /// Required when it is a texture: `GL_LINEAR` when true, `GL_NEAREST`
    /// when false.
    pub bilinear: Option<bool>,
}

/// One target a chain declares (`PostChain.parseTargetNode`): a name on its
/// own, or an object with its size. No size means the screen's size
/// (`addTempTarget` with the chain's `screenWidth`/`screenHeight`); every
/// target is cleared to transparent black when it is made.
#[derive(Clone, Debug, PartialEq)]
pub struct Target {
    pub name: String,
    pub width: Option<u32>,
    pub height: Option<u32>,
}

/// One pass of a chain (`PostChain.parsePassNode`): the program it runs, the
/// target it reads and the one it writes, whether it samples linearly
/// (`use_linear_filter`, the pass's `filterMode`), its auxiliary targets, and
/// the uniforms it sets, by name, each with its values
/// (`parseUniformNode`: one to four floats).
#[derive(Clone, Debug, PartialEq)]
pub struct PassConfig {
    pub program: String,
    pub input: String,
    pub output: String,
    pub linear: bool,
    pub aux: Vec<Aux>,
    pub uniforms: BTreeMap<String, Vec<f32>>,
}

/// A chain (`PostChain.load` over `shaders/post/<name>.json`).
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub targets: Vec<Target>,
    pub passes: Vec<PassConfig>,
}

fn numbers(v: &Value) -> Result<Vec<f32>, String> {
    let a = v.as_array().ok_or("values that are not an array")?;
    a.iter()
        .map(|x| {
            x.as_f64()
                .map(|x| x as f32)
                .ok_or_else(|| "a value that is not a number".to_owned())
        })
        .collect()
}

/// One program (`EffectInstance` over `shaders/program/<name>.json`): the
/// vertex and fragment shaders it runs, the samplers it reads, and its
/// uniforms' defaults.
#[derive(Clone, Debug, PartialEq)]
pub struct Program {
    /// The vertex shader as an id (`program/<name>`), for `post_glsl` and the
    /// stand-ins.
    pub vertex: String,
    /// The fragment shader as an id (`program/<name>`).
    pub fragment: String,
    /// The sampler names, in order (`DiffuseSampler` first).
    pub samplers: Vec<String>,
    /// The uniforms' defaults, by name.
    pub uniforms: BTreeMap<String, Uniform>,
}

impl Program {
    pub fn parse(text: &str, id: &str) -> Result<Self, String> {
        let json: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let (ns, _) = id.split_once(':').unwrap_or(("minecraft", id));
        let shader = |key: &str| -> Result<String, String> {
            let name = json
                .get(key)
                .and_then(Value::as_str)
                .ok_or(format!("a program without {key}"))?;
            Ok(format!("{ns}:program/{name}"))
        };
        let mut samplers = Vec::new();
        for s in json
            .get("samplers")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            samplers.push(
                s.get("name")
                    .and_then(Value::as_str)
                    .ok_or("a sampler without a name")?
                    .to_owned(),
            );
        }
        let mut uniforms = BTreeMap::new();
        for u in json
            .get("uniforms")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let name = u
                .get("name")
                .and_then(Value::as_str)
                .ok_or("a uniform without a name")?;
            let kind = u
                .get("type")
                .and_then(Value::as_str)
                .ok_or(format!("the uniform {name} without a type"))?;
            let count =
                u.get("count")
                    .and_then(Value::as_u64)
                    .ok_or(format!("the uniform {name} without a count"))? as usize;
            let values = numbers(&u["values"])?;
            if values.len() != count {
                return Err(format!("the uniform {name} has the wrong count"));
            }
            let uniform = match kind {
                "float" | "matrix4x4" => Uniform::from_floats(&values)?,
                "int" => match values.as_slice() {
                    [v] => Uniform::Int(*v as i32),
                    [x, y, z] => Uniform::IVec3([*x as i32, *y as i32, *z as i32]),
                    _ => return Err(format!("the uniform {name} has the wrong count")),
                },
                other => return Err(format!("unknown uniform type {other}")),
            };
            uniforms.insert(name.to_owned(), uniform);
        }
        Ok(Program {
            vertex: shader("vertex")?,
            fragment: shader("fragment")?,
            samplers,
            uniforms,
        })
    }

    /// `EffectInstance`'s program file, by its (namespaced) name.
    pub fn load(root: &Path, id: &str) -> Result<Self, String> {
        let (ns, path) = id.split_once(':').unwrap_or(("minecraft", id));
        let file = root
            .join("assets")
            .join(ns)
            .join("shaders/program")
            .join(format!("{path}.json"));
        let text =
            std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
        Self::parse(&text, id)
    }
}

impl Config {
    /// `PostChain.load` over the file's text.
    pub fn parse(text: &str) -> Result<Self, String> {
        let json: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let mut targets = Vec::new();
        for (n, t) in json
            .get("targets")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .enumerate()
        {
            // parseTargetNode: a name on its own, or an object with its size.
            let target = match t {
                Value::String(name) => Target {
                    name: normalise(name),
                    width: None,
                    height: None,
                },
                Value::Object(_) => {
                    let name = t
                        .get("name")
                        .and_then(Value::as_str)
                        .ok_or(format!("target {n}: no name"))?;
                    let size = |key: &str| -> Result<Option<u32>, String> {
                        match t.get(key) {
                            None => Ok(None),
                            Some(v) => match v.as_u64() {
                                Some(n) if n > 0 => Ok(Some(n as u32)),
                                _ => Err(format!("target {name}: a bad {key}")),
                            },
                        }
                    };
                    Target {
                        name: normalise(name),
                        width: size("width")?,
                        height: size("height")?,
                    }
                }
                _ => return Err(format!("target {n}: a bad target")),
            };
            if targets.iter().any(|x: &Target| x.name == target.name) {
                return Err(format!("a duplicate target: {}", target.name));
            }
            targets.push(target);
        }
        let mut passes = Vec::new();
        for (n, p) in json
            .get("passes")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .enumerate()
        {
            let text = |key: &str| -> Result<String, String> {
                p.get(key)
                    .and_then(Value::as_str)
                    .map(normalise)
                    .ok_or(format!("pass {n}: no {key}"))
            };
            let mut aux = Vec::new();
            for a in p
                .get("auxtargets")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                let name = a
                    .get("name")
                    .and_then(Value::as_str)
                    .ok_or(format!("pass {n}: an auxtarget without a name"))?;
                let mut id = a
                    .get("id")
                    .and_then(Value::as_str)
                    .ok_or(format!("pass {n}: an auxtarget without an id"))?
                    .to_owned();
                // A `:depth` id reads the target's depth buffer.
                let depth = id.ends_with(":depth");
                if depth {
                    id.truncate(id.rfind(':').unwrap_or(id.len()));
                }
                let size = |key: &str| -> Result<Option<u32>, String> {
                    match a.get(key) {
                        None => Ok(None),
                        Some(v) => match v.as_u64() {
                            Some(n) if n > 0 => Ok(Some(n as u32)),
                            _ => Err(format!("pass {n}: a bad {key}")),
                        },
                    }
                };
                aux.push(Aux {
                    name: name.to_owned(),
                    id: normalise(&id),
                    depth,
                    width: size("width")?,
                    height: size("height")?,
                    bilinear: a.get("bilinear").and_then(Value::as_bool),
                });
            }
            let mut uniforms = BTreeMap::new();
            for u in p
                .get("uniforms")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                let name = u
                    .get("name")
                    .and_then(Value::as_str)
                    .ok_or(format!("pass {n}: a uniform without a name"))?;
                let values = numbers(&u["values"])?;
                if values.len() > 4 {
                    return Err(format!("pass {n}: the uniform {name} has too many values"));
                }
                uniforms.insert(name.to_owned(), values);
            }
            passes.push(PassConfig {
                program: text("name")?,
                input: text("intarget")?,
                output: text("outtarget")?,
                linear: p
                    .get("use_linear_filter")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
                aux,
                uniforms,
            });
        }
        Ok(Config { targets, passes })
    }

    /// The targets a pass reads or writes that the chain does not declare.
    /// `PostChain.load` only runs a chain whose external targets are the
    /// frame's (`minecraft:main`); an `auxtarget` naming anything else is a
    /// texture, resolved when the pass loads.
    pub fn external_targets(&self) -> HashSet<&str> {
        let mut out = HashSet::new();
        for p in &self.passes {
            for id in [&p.input, &p.output] {
                if !self.targets.iter().any(|t| t.name == *id) {
                    out.insert(id.as_str());
                }
            }
        }
        out
    }

    /// A pass's uniforms: the program's defaults, with the chain's values over
    /// them (`PostChain.parseUniformNode` sets a uniform the program declares;
    /// a value list of none leaves the default). Every chain uniform must be
    /// one the program declares.
    pub fn merged_uniforms(
        program: &Program,
        pass: &PassConfig,
    ) -> Result<BTreeMap<String, Uniform>, String> {
        let mut uniforms = program.uniforms.clone();
        for (name, values) in &pass.uniforms {
            if !program.uniforms.contains_key(name) {
                return Err(format!("a uniform the program does not declare: {name}"));
            }
            if !values.is_empty() {
                uniforms.insert(name.clone(), Uniform::from_floats(values)?);
            }
        }
        Ok(uniforms)
    }
}

/// A stand-in for a vanilla vertex shader: its entry point, its uniform block
/// and the block's fields, in the order the WGSL reads them. Every 1.21.1 post
/// vertex shader only sets `texCoord` (and `rotscale` its `scaledCoord`); the
/// `blur`/`sobel` `sampleStep` is recomputed in the fragment stand-ins.
const VERTEX: [(&str, &str, &str, &[&str]); 5] = [
    ("minecraft:program/screenquad", "vs_quad_gl", "", &[]),
    ("minecraft:program/blit", "vs_quad_gl", "", &[]),
    ("minecraft:program/blur", "vs_quad_gl", "", &[]),
    ("minecraft:program/sobel", "vs_quad_gl", "", &[]),
    (
        "minecraft:program/rotscale",
        "vs_rotscale",
        "RotScaleConfig",
        &["InScale", "InOffset", "InRotation"],
    ),
];
// The stand-ins are the fallback for a pass whose GLSL is missing or does not translate.
/// A stand-in for a vanilla fragment shader: entry point, uniform block, the
/// block's fields in the order the WGSL reads them, and how many samplers it
/// reads (`DiffuseSampler`, then the program's second sampler).
const FRAGMENT: [(&str, &str, &str, &[&str], usize); 6] = [
    (
        "minecraft:program/invert",
        "fs_invert",
        "InvertConfig",
        &["InverseAmount"],
        1,
    ),
    (
        "minecraft:program/blit",
        "fs_blit",
        "BlitConfig",
        &["ColorModulate"],
        1,
    ),
    (
        "minecraft:program/bits",
        "fs_bits",
        "BitsConfig",
        &["Resolution", "MosaicSize"],
        1,
    ),
    (
        "minecraft:program/color_convolve",
        "fs_color_convolve",
        "ColorConfig",
        &["RedMatrix", "GreenMatrix", "BlueMatrix"],
        1,
    ),
    (
        "minecraft:program/box_blur",
        "fs_box_blur",
        "BlurConfig",
        &["BlurDir", "Radius"],
        1,
    ),
    (
        "minecraft:program/spiderclip",
        "fs_spiderclip",
        "SpiderConfig",
        &["Scissor", "Vignette"],
        2,
    ),
];

/// A stand-in uniform block, packed as std140 from the pass's uniforms: each
/// field from the chain's value for it, else the program's default.
fn block_for(
    fields: &[&str],
    uniforms: &BTreeMap<String, Uniform>,
) -> Result<[u8; BLOCK_BYTES], String> {
    let values: Vec<Uniform> = fields
        .iter()
        .map(|f| {
            uniforms
                .get(*f)
                .copied()
                .ok_or(format!("the uniform block is missing {f}"))
        })
        .collect::<Result<_, _>>()?;
    pack_block(&values)
}

/// A pass input resolved against the chain's targets.
#[derive(Clone, Copy)]
enum Src {
    Target {
        index: usize,
        depth: bool,
    },
    /// `Chain::images`.
    Image(usize),
}

#[derive(Clone, Copy)]
struct InputRef {
    src: Src,
    bilinear: bool,
}

/// What a translated shader's uniform block is bound to.
enum Block {
    /// `SamplerInfo`: `OutSize`, then each input's size.
    Info,
    /// `Globals` (`GlobalSettingsUniform`).
    Globals,
    /// One of the pass's `uniforms` groups.
    Custom(wgpu::Buffer),
    /// A block the request sets every frame (`Extras::blocks`), by name.
    Dynamic(String, wgpu::Buffer),
}

/// A pass running the resources' own GLSL, translated by `post_glsl`.
struct Translated {
    layout: wgpu::BindGroupLayout,
    vertex: wgpu::ShaderModule,
    fragment: wgpu::ShaderModule,
    pipelines: HashMap<wgpu::TextureFormat, wgpu::RenderPipeline>,
    /// Binding and what it holds.
    blocks: Vec<(u32, Block)>,
    /// A sampler's texture binding (the sampler object follows) and the input it reads.
    samplers: Vec<(u32, usize)>,
}

impl Translated {
    fn ensure_pipeline(&mut self, device: &wgpu::Device, format: wgpu::TextureFormat) {
        if self.pipelines.contains_key(&format) {
            return;
        }
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Post effect"),
            bind_group_layouts: &[Some(&self.layout)],
            ..Default::default()
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Post effect pass"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &self.vertex,
                entry_point: Some("main"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &self.fragment,
                entry_point: Some("main"),
                // ColorTargetState.DEFAULT: no blending.
                targets: &[Some(format.into())],
                compilation_options: Default::default(),
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        });
        self.pipelines.insert(format, pipeline);
    }
}

struct Pass {
    /// Every input in the chain's order (translated passes).
    refs: Vec<InputRef>,
    translated: Option<Translated>,
    vs: &'static str,
    fs: &'static str,
    /// Per sampler slot: the target read and its filter.
    inputs: [(usize, bool); 2],
    output: usize,
    info: wgpu::Buffer,
    vs_block: wgpu::Buffer,
    fs_block: wgpu::Buffer,
}

/// A loaded chain (`PostChain`): its targets are 0 = the frame, then the internal
/// ones in id order.
struct Chain {
    targets: Vec<(String, InternalTarget)>,
    passes: Vec<Pass>,
    /// Textures for `targets[1..]`, with the size they were made at.
    textures: Vec<(wgpu::Texture, wgpu::TextureView)>,
    /// A depth buffer per target a pass reads the depth of (`DEFAULT_DEPTH`, cleared to 1;
    /// the frame's own when it has one).
    depths: Vec<Option<(wgpu::Texture, wgpu::TextureView)>>,
    /// The `textures/effect/` images the passes read, with their size.
    images: Vec<(wgpu::Texture, wgpu::TextureView, [u32; 2])>,
    size: [u32; 2],
}

/// What a frame asks for.
pub struct Request<'a> {
    /// `GameRenderer.requestedPostEffects`, in order.
    pub effects: &'a [String],
    /// The active resource root (`assets/<namespace>/shaders/post/<path>.json`).
    pub root: &'a Path,
    /// `menuBackgroundBlurriness`, the radius of a `box_blur` pass with `Radius` 0.
    pub menu_blur_radius: f32,
    /// What the `Globals` block holds besides the screen size and the blur radius.
    pub globals: Globals,
    /// What resource packs' Polytone post chains add, when a pack has some.
    pub extras: Option<&'a Extras>,
}

/// What resource packs' Polytone post chains add to every chain (#11486, wiki "Shaders"): their
/// declared targets (`post_targets`), kept between frames, and uniform blocks set every frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Extras {
    pub targets: BTreeMap<String, InternalTarget>,
    /// Each block's std140 bytes, by its name (`PolyGlobals`, an expression uniform's).
    pub blocks: BTreeMap<String, Vec<u8>>,
}

/// `GlobalSettingsUniform.update`'s other values.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Globals {
    pub camera_block_pos: [i32; 3],
    pub glint_alpha: f32,
    /// The camera's offset inside its block.
    pub camera_offset: [f32; 3],
    /// `(gameTime % 24000 + partialTick) / 24000`.
    pub game_time: f32,
    pub use_rgss: bool,
}

impl Globals {
    /// The std140 block: `ivec3, float, vec3, float, vec2, int, int`.
    pub(crate) fn bytes(&self, size: [u32; 2], menu_blur_radius: i32) -> [u8; 48] {
        let mut out = Vec::with_capacity(48);
        for v in self.camera_block_pos {
            out.extend_from_slice(&v.to_le_bytes());
        }
        out.extend_from_slice(&self.glint_alpha.to_le_bytes());
        for v in self.camera_offset {
            out.extend_from_slice(&v.to_le_bytes());
        }
        out.extend_from_slice(&self.game_time.to_le_bytes());
        out.extend_from_slice(&(size[0] as f32).to_le_bytes());
        out.extend_from_slice(&(size[1] as f32).to_le_bytes());
        out.extend_from_slice(&menu_blur_radius.to_le_bytes());
        out.extend_from_slice(&i32::from(self.use_rgss).to_le_bytes());
        out.try_into().expect("48 bytes")
    }
}

impl<'a> Request<'a> {
    /// No chains.
    pub fn none() -> Self {
        Request {
            effects: &[],
            root: Path::new(""),
            menu_blur_radius: 0.0,
            globals: Globals::default(),
            extras: None,
        }
    }
}

/// Every chain, the pipelines and the frame copy they work on.
pub struct PostEffects {
    layout: wgpu::BindGroupLayout,
    shader: wgpu::ShaderModule,
    pipelines: HashMap<(&'static str, &'static str, wgpu::TextureFormat), wgpu::RenderPipeline>,
    nearest: wgpu::Sampler,
    bilinear: wgpu::Sampler,
    /// The chains, by id; `None` when the file is missing.
    chains: HashMap<String, Option<Chain>>,
    /// `GameRenderer.failedPostEffects`.
    failed: HashSet<String>,
    root: PathBuf,
    /// The frame as the chains see `minecraft:main`.
    work: Option<(wgpu::Texture, wgpu::TextureView)>,
    /// The frame as copied, before it is flipped into `work`.
    staging: Option<(wgpu::Texture, wgpu::TextureView)>,
    /// The flip between the frame and GL's rows.
    blit: Option<Pass>,
    /// The `Globals` block.
    globals: wgpu::Buffer,
    /// Chains loading on a thread of their own ([`PostEffects::preload`]), for the
    /// root they load from; `pending` until they arrive.
    preloading: Option<(PathBuf, mpsc::Receiver<Preloaded>)>,
    pending: HashSet<String>,
    /// This frame's `Extras::blocks`.
    extra_blocks: BTreeMap<String, Vec<u8>>,
    /// The frame's depth with GL's rows, for the passes that read `minecraft:main`'s: the
    /// pipeline, and the texture at the frame's size.
    gl_depth: Option<(wgpu::BindGroupLayout, wgpu::RenderPipeline)>,
    gl_depth_target: Option<(wgpu::Texture, wgpu::TextureView)>,
}

/// The frame's depth with its rows flipped as the chains' colour is (row 0 at the bottom). Its
/// values stay: 26.3 keeps reverse-Z depth as Horizon does (the sky is 0), and packs' post
/// shaders read it so.
const GL_DEPTH_WGSL: &str = r#"
@group(0) @binding(0) var depth: texture_depth_2d;
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4<f32>(p * 2.0 - 1.0, 0.0, 1.0);
}
@fragment fn fs(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
    let size = textureDimensions(depth);
    let x = min(u32(at.x), size.x - 1u);
    let y = size.y - 1u - min(u32(at.y), size.y - 1u);
    return vec4<f32>(textureLoad(depth, vec2<u32>(x, y), 0), 0.0, 0.0, 1.0);
}
"#;

/// A chain [`PostEffects::preload`] loaded, by id.
type Preloaded = (String, Result<Option<Chain>, String>);

/// The chains a spectated entity applies (`GameRenderer.checkEntityPostEffect`): the
/// first frame through a creeper's eyes compiled its pipelines, a 0.1-0.9 s freeze on
/// the Mac mini.
pub const SPECTATOR_CHAINS: [&str; 3] =
    ["minecraft:creeper", "minecraft:spider", "minecraft:invert"];

fn resource_path(root: &Path, id: &str) -> PathBuf {
    let (ns, path) = id.split_once(':').unwrap_or(("minecraft", id));
    root.join("assets")
        .join(ns)
        .join("shaders/post")
        .join(format!("{path}.json"))
}

/// The members of a translated shader's uniform block, in order, by name.
fn block_member_names(module: &naga::Module, block: &str) -> Option<Vec<String>> {
    for (_, var) in module.global_variables.iter() {
        if var.name.as_deref() != Some(block) {
            continue;
        }
        if let naga::TypeInner::Struct { ref members, .. } = module.types[var.ty].inner {
            return Some(
                members
                    .iter()
                    .map(|m| m.name.clone().unwrap_or_default())
                    .collect(),
            );
        }
        return None;
    }
    None
}

impl PostEffects {
    pub fn new(device: &wgpu::Device) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Post effects"),
            source: wgpu::ShaderSource::Wgsl(include_str!("post_chain.wgsl").into()),
        });
        let uniform = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };
        let texture = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        };
        let sampler = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
            count: None,
        };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Post effect bindings"),
            entries: &[
                uniform(0),
                uniform(1),
                uniform(2),
                texture(3),
                sampler(4),
                texture(5),
                sampler(6),
            ],
        });
        // SamplerCache.getClampToEdge.
        let make = |filter| {
            device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("Post effect"),
                mag_filter: filter,
                min_filter: filter,
                address_mode_u: wgpu::AddressMode::ClampToEdge,
                address_mode_v: wgpu::AddressMode::ClampToEdge,
                ..Default::default()
            })
        };
        Self {
            layout,
            shader,
            pipelines: HashMap::new(),
            nearest: make(wgpu::FilterMode::Nearest),
            bilinear: make(wgpu::FilterMode::Linear),
            chains: HashMap::new(),
            failed: HashSet::new(),
            preloading: None,
            pending: HashSet::new(),
            extra_blocks: BTreeMap::new(),
            gl_depth: None,
            gl_depth_target: None,
            root: PathBuf::new(),
            work: None,
            staging: None,
            blit: None,
            globals: device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Post effect globals"),
                size: UNIFORM_BYTES,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
        }
    }

    /// Forget chains loaded from another root, and the failures with them:
    /// a resource reload rebuilds the chains.
    fn use_root(&mut self, root: &Path) {
        if self.root != root {
            self.root = root.to_owned();
            self.chains.clear();
            self.failed.clear();
            self.preloading = None;
            self.pending.clear();
        }
    }

    /// Loads the `ids` chains (namespaced) not loaded yet and compiles their pipelines for
    /// `format`, on a thread of their own: `apply` leaves a chain out until it has
    /// arrived instead of compiling it in the frame that first asks for it.
    pub fn preload(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        root: &Path,
        ids: &[&str],
        format: wgpu::TextureFormat,
    ) {
        self.use_root(root);
        if self.preloading.is_some() {
            return;
        }
        let ids: Vec<String> = ids
            .iter()
            .filter(|id| !self.chains.contains_key(**id) && !self.failed.contains(**id))
            .map(|id| normalise(id))
            .collect();
        if ids.is_empty() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        let (device, queue, root) = (device.clone(), queue.clone(), root.to_owned());
        let format = format.remove_srgb_suffix();
        let spawned = std::thread::Builder::new()
            .name("Post effects".into())
            .spawn({
                let ids = ids.clone();
                move || {
                    for id in ids {
                        let mut chain = Self::load(&root, &device, &queue, &id, &Extras::default());
                        if let Ok(Some(chain)) = &mut chain {
                            for pass in &mut chain.passes {
                                if let Some(translated) = &mut pass.translated {
                                    translated.ensure_pipeline(&device, format);
                                }
                            }
                        }
                        if tx.send((id, chain)).is_err() {
                            return;
                        }
                    }
                }
            });
        if spawned.is_ok() {
            self.pending.extend(ids);
            self.preloading = Some((self.root.clone(), rx));
        }
    }

    /// Takes the chains `preload` has finished.
    fn collect_preloaded(&mut self) {
        let Some((root, rx)) = &self.preloading else {
            return;
        };
        if *root != self.root {
            self.preloading = None;
            self.pending.clear();
            return;
        }
        loop {
            match rx.try_recv() {
                Ok((id, loaded)) => {
                    self.pending.remove(&id);
                    let loaded = loaded.unwrap_or_else(|e| {
                        log::warn!("Failed to load post effect {id}: {e}");
                        self.failed.insert(id.clone());
                        None
                    });
                    self.chains.insert(id, loaded);
                }
                Err(mpsc::TryRecvError::Empty) => return,
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.preloading = None;
                    self.pending.clear();
                    return;
                }
            }
        }
    }

    fn pipeline(
        &mut self,
        device: &wgpu::Device,
        key: (&'static str, &'static str),
        format: wgpu::TextureFormat,
    ) -> &wgpu::RenderPipeline {
        let layout = &self.layout;
        let shader = &self.shader;
        self.pipelines
            .entry((key.0, key.1, format))
            .or_insert_with(|| {
                let pipeline_layout =
                    device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                        label: Some("Post effect"),
                        bind_group_layouts: &[Some(layout)],
                        ..Default::default()
                    });
                device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                    label: Some("Post effect pass"),
                    layout: Some(&pipeline_layout),
                    vertex: wgpu::VertexState {
                        module: shader,
                        entry_point: Some(key.0),
                        buffers: &[],
                        compilation_options: Default::default(),
                    },
                    fragment: Some(wgpu::FragmentState {
                        module: shader,
                        entry_point: Some(key.1),
                        // ColorTargetState.DEFAULT: no blending.
                        targets: &[Some(format.into())],
                        compilation_options: Default::default(),
                    }),
                    primitive: Default::default(),
                    depth_stencil: None,
                    multisample: Default::default(),
                    multiview_mask: None,
                    cache: None,
                })
            })
    }

    /// `PostChain.load` for the file of `id`: `Ok(None)` when it does not exist.
    fn load(
        root: &Path,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        id: &str,
        extras: &Extras,
    ) -> Result<Option<Chain>, String> {
        let Ok(text) = std::fs::read_to_string(resource_path(root, id)) else {
            return Ok(None);
        };
        let config = Config::parse(&text)?;
        // The frame is the one external target Horizon has: anything else a
        // pass reads or writes must be declared by the chain.
        if let Some(bad) = config.external_targets().into_iter().find(|t| *t != MAIN) {
            return Err(format!(
                "Referenced external targets are not available in this context: [{bad}]"
            ));
        }
        // `PostChain.addTempTarget`: every declared target at its size, or the
        // screen's, cleared to transparent black when it is made.
        let mut targets: Vec<(String, InternalTarget)> = std::iter::once((
            MAIN.to_owned(),
            InternalTarget {
                width: None,
                height: None,
                persistent: true,
                clear: [0.0; 4],
            },
        ))
        .chain(config.targets.iter().map(|t| {
            (
                t.name.clone(),
                InternalTarget {
                    width: t.width,
                    height: t.height,
                    persistent: false,
                    clear: [0.0; 4],
                },
            )
        }))
        .collect();
        for (target, t) in &extras.targets {
            if !targets.iter().any(|(n, _)| n == target) {
                targets.push((target.clone(), t.clone()));
            }
        }
        let index = |name: &str| targets.iter().position(|(t, _)| t == name);
        let mut images = Vec::new();
        let mut programs: HashMap<String, Program> = HashMap::new();
        let mut passes = Vec::new();
        for (n, p) in config.passes.iter().enumerate() {
            let output = index(&p.output).ok_or("a target is missing")?;
            // Each pass names its program once; the chain fails when it has none.
            let program = match programs.get(&p.program) {
                Some(program) => program.clone(),
                None => {
                    let program = Program::load(root, &p.program)?;
                    programs.insert(p.program.clone(), program.clone());
                    program
                }
            };
            let uniforms = Config::merged_uniforms(&program, p)?;
            let inputs = Self::inputs(n, p, &index)?;
            let pass = match Self::translated_pass(
                root,
                device,
                queue,
                n,
                &program,
                &uniforms,
                &inputs,
                output,
                &index,
                &mut images,
                extras,
            ) {
                Ok(pass) => pass,
                Err(e) => match Self::standin_pass(
                    device, queue, n, &program, &uniforms, &inputs, output, &index,
                ) {
                    Ok(pass) => {
                        log::debug!("post effect {id} pass {n} uses the built-in shaders: {e}");
                        pass
                    }
                    Err(_) => return Err(e),
                },
            };
            passes.push(pass);
        }
        Ok(Some(Chain {
            targets,
            passes,
            textures: Vec::new(),
            depths: Vec::new(),
            images,
            size: [0, 0],
        }))
    }

    /// A pass's inputs (`PostChain.parsePassNode`): `DiffuseSampler` reads the
    /// pass's own input target, and each `auxtarget` its target, its depth
    /// buffer, or its texture. A target samples with the pass's filter mode
    /// (`use_linear_filter`, the pass's `filterMode`); a texture with its own
    /// `bilinear`, and the size the chain declares for it.
    fn inputs(
        n: usize,
        p: &PassConfig,
        index: &dyn Fn(&str) -> Option<usize>,
    ) -> Result<Vec<Input>, String> {
        let mut inputs = vec![Input {
            sampler: "DiffuseSampler".into(),
            source: Source::Target {
                id: p.input.clone(),
                depth: false,
            },
            bilinear: p.linear,
        }];
        for a in &p.aux {
            let source = if index(&a.id).is_some() {
                Source::Target {
                    id: a.id.clone(),
                    depth: a.depth,
                }
            } else if a.depth {
                // A depth `auxtarget` needs its target to exist.
                return Err(format!("pass {n}: an unknown target: {}", a.id));
            } else {
                let size = match (a.width, a.height) {
                    (Some(w), Some(h)) => [w, h],
                    _ => return Err(format!("pass {n}: a texture input needs a size")),
                };
                Source::Texture {
                    location: a.id.clone(),
                    size,
                }
            };
            let bilinear = if matches!(source, Source::Texture { .. }) {
                a.bilinear
                    .ok_or(format!("pass {n}: a texture input needs bilinear"))?
            } else {
                p.linear
            };
            inputs.push(Input {
                sampler: a.name.clone(),
                source,
                bilinear,
            });
        }
        Ok(inputs)
    }

    /// A pass over the resources' own GLSL (`EffectInstance` over the
    /// program's shaders). 1.21.1's GLSL declares its uniforms one by one,
    /// not as std140 blocks, so it does not translate; a pack's block-style
    /// GLSL does, and its blocks are packed from the pass's uniforms, member
    /// by member.
    #[allow(clippy::too_many_arguments)]
    fn translated_pass(
        root: &Path,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        n: usize,
        program: &Program,
        uniforms: &BTreeMap<String, Uniform>,
        inputs: &[Input],
        output: usize,
        index: &dyn Fn(&str) -> Option<usize>,
        images: &mut Vec<(wgpu::Texture, wgpu::TextureView, [u32; 2])>,
        extras: &Extras,
    ) -> Result<Pass, String> {
        let translated = crate::post_glsl::translate(root, &program.vertex, &program.fragment)?;
        let mut refs = Vec::new();
        for input in inputs {
            let src = match &input.source {
                Source::Target { id, depth } => {
                    let target = index(id).ok_or("a target is missing")?;
                    if target == output && !depth {
                        return Err(format!("pass {n}: reads the target it writes"));
                    }
                    Src::Target {
                        index: target,
                        depth: *depth,
                    }
                }
                Source::Texture { location, size } => {
                    images.push(Self::image(root, device, queue, location, *size)?);
                    Src::Image(images.len() - 1)
                }
            };
            refs.push(InputRef {
                src,
                bilinear: input.bilinear,
            });
        }
        let mut pass = Pass::new(device, "", "", [(0, false); 2], output);
        let mut entries = Vec::new();
        let mut blocks = Vec::new();
        for (name, binding) in &translated.blocks {
            let block = match name.as_str() {
                "SamplerInfo" => Block::Info,
                "Globals" => Block::Globals,
                other if extras.blocks.contains_key(other) => {
                    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
                        label: Some("Post effect pack uniforms"),
                        size: UNIFORM_BYTES,
                        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                        mapped_at_creation: false,
                    });
                    Block::Dynamic(other.to_owned(), buffer)
                }
                other => {
                    let members = block_member_names(&translated.vertex, other)
                        .or_else(|| block_member_names(&translated.fragment, other))
                        .ok_or(format!("pass {n}: the uniform block {other} is missing"))?;
                    let values: Vec<Uniform> = members
                        .iter()
                        .map(|m| {
                            uniforms.get(m).copied().ok_or(format!(
                                "pass {n}: the uniform block {other} is missing {m}"
                            ))
                        })
                        .collect::<Result<_, _>>()?;
                    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
                        label: Some("Post effect uniforms"),
                        size: UNIFORM_BYTES,
                        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                        mapped_at_creation: false,
                    });
                    queue.write_buffer(&buffer, 0, &pack_block(&values)?);
                    Block::Custom(buffer)
                }
            };
            entries.push(wgpu::BindGroupLayoutEntry {
                binding: *binding,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            });
            blocks.push((*binding, block));
        }
        let mut samplers = Vec::new();
        for (name, texture) in &translated.samplers {
            let slot = inputs
                .iter()
                .position(|i| i.sampler == *name)
                .ok_or(format!("pass {n}: no input for the sampler {name}"))?;
            // A depth buffer is read unfiltered.
            let depth = matches!(refs[slot].src, Src::Target { depth: true, .. });
            entries.push(wgpu::BindGroupLayoutEntry {
                binding: *texture,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: !depth },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            });
            entries.push(wgpu::BindGroupLayoutEntry {
                binding: texture + 1,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Sampler(if depth {
                    wgpu::SamplerBindingType::NonFiltering
                } else {
                    wgpu::SamplerBindingType::Filtering
                }),
                count: None,
            });
            samplers.push((*texture, slot));
        }
        let module = |module: naga::Module| {
            device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("Post effect shader"),
                source: wgpu::ShaderSource::Naga(std::borrow::Cow::Owned(module)),
            })
        };
        pass.refs = refs;
        pass.translated = Some(Translated {
            layout: device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("Post effect bindings"),
                entries: &entries,
            }),
            vertex: module(translated.vertex),
            fragment: module(translated.fragment),
            pipelines: HashMap::new(),
            blocks,
            samplers,
        });
        Ok(pass)
    }

    /// A pass over Horizon's WGSL stand-ins for the vanilla post shaders.
    fn standin_pass(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        n: usize,
        program: &Program,
        uniforms: &BTreeMap<String, Uniform>,
        inputs: &[Input],
        output: usize,
        index: &dyn Fn(&str) -> Option<usize>,
    ) -> Result<Pass, String> {
        let &(_, vs, _vs_block, vs_fields) = VERTEX
            .iter()
            .find(|v| v.0 == program.vertex)
            .ok_or(format!("pass {n}: no vertex shader {}", program.vertex))?;
        let &(_, fs, _fs_block, fs_fields, samplers) = FRAGMENT
            .iter()
            .find(|f| f.0 == program.fragment)
            .ok_or(format!("pass {n}: no fragment shader {}", program.fragment))?;
        if program.samplers.len() < samplers {
            return Err(format!(
                "pass {n}: {} needs {samplers} samplers",
                program.fragment
            ));
        }
        let mut pass_inputs = [(0, false); 2];
        for (slot, name) in program.samplers.iter().enumerate().take(samplers) {
            let input = inputs
                .iter()
                .find(|i| i.sampler == *name)
                .ok_or(format!("pass {n}: no input for the sampler {name}"))?;
            let Source::Target { id, depth: false } = &input.source else {
                return Err(format!(
                    "pass {n}: the built-in shaders read target colours"
                ));
            };
            let target = index(id).ok_or("a target is missing")?;
            if target == output {
                return Err(format!("pass {n}: reads the target it writes"));
            }
            pass_inputs[slot] = (target, input.bilinear);
        }
        // A shader reading one sampler binds the same texture to the other,
        // never the target it writes.
        if samplers == 1 {
            pass_inputs[1] = pass_inputs[0];
        }
        let pass = Pass::new(device, vs, fs, pass_inputs, output);
        queue.write_buffer(
            &pass.vs_block,
            0,
            &block_for(vs_fields, uniforms).map_err(|e| format!("pass {n}: {e}"))?,
        );
        queue.write_buffer(
            &pass.fs_block,
            0,
            &block_for(fs_fields, uniforms).map_err(|e| format!("pass {n}: {e}"))?,
        );
        Ok(pass)
    }

    /// A texture an `auxtarget` names, by its resource location
    /// (`PostChain.parsePassNode` binds it through the `TextureManager`).
    /// `size` is the size the chain declares for it: the shader is told that
    /// size, whatever the image file holds.
    fn image(
        root: &Path,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        location: &str,
        size: [u32; 2],
    ) -> Result<(wgpu::Texture, wgpu::TextureView, [u32; 2]), String> {
        let (ns, path) = location.split_once(':').unwrap_or(("minecraft", location));
        let mut file = root.join("assets").join(ns).join(path);
        if !file.exists() && !path.ends_with(".png") {
            file.set_extension("png");
        }
        let mut decoder = png::Decoder::new(std::io::BufReader::new(
            std::fs::File::open(&file).map_err(|e| format!("{}: {e}", file.display()))?,
        ));
        // As the other resource-pack images: stb_image never checks chunk CRCs.
        decoder.ignore_checksums(true);
        decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
        let mut reader = decoder.read_info().map_err(|e| e.to_string())?;
        let mut data = vec![0; reader.output_buffer_size().ok_or("a huge image")?];
        let info = reader.next_frame(&mut data).map_err(|e| e.to_string())?;
        let rgba: Vec<u8> = match info.color_type {
            png::ColorType::Rgba => data[..info.buffer_size()].to_vec(),
            png::ColorType::Rgb => data[..info.buffer_size()]
                .as_chunks::<3>()
                .0
                .iter()
                .flat_map(|p| [p[0], p[1], p[2], 255])
                .collect(),
            png::ColorType::Grayscale => data[..info.buffer_size()]
                .iter()
                .flat_map(|g| [*g, *g, *g, 255])
                .collect(),
            png::ColorType::GrayscaleAlpha => data[..info.buffer_size()]
                .as_chunks::<2>()
                .0
                .iter()
                .flat_map(|p| [p[0], p[0], p[0], p[1]])
                .collect(),
            png::ColorType::Indexed => return Err("an indexed image".into()),
        };
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Post effect image"),
            size: wgpu::Extent3d {
                width: info.width,
                height: info.height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        queue.write_texture(
            texture.as_image_copy(),
            &rgba,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(info.width * 4),
                rows_per_image: Some(info.height),
            },
            wgpu::Extent3d {
                width: info.width,
                height: info.height,
                depth_or_array_layers: 1,
            },
        );
        let view = texture.create_view(&Default::default());
        Ok((texture, view, size))
    }

    fn texture(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        size: [u32; 2],
    ) -> (wgpu::Texture, wgpu::TextureView) {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Post effect target"),
            size: wgpu::Extent3d {
                width: size[0],
                height: size[1],
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let view = texture.create_view(&Default::default());
        (texture, view)
    }

    /// Runs the chains `req` names over `frame` (the frame's texture, copied from)
    /// and puts the result on `target` (its view): `PostChain.process`, after
    /// the level and before the GUI. `frame` must allow `COPY_SRC`. `depth` is the frame's
    /// depth buffer, for a pass that reads the depth of `minecraft:main` (it must
    /// allow `TEXTURE_BINDING`; without it that depth reads as 1). Returns whether
    /// any chain ran.
    #[allow(clippy::too_many_arguments)]
    pub fn apply(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        frame: &wgpu::Texture,
        target: &wgpu::TextureView,
        size: [u32; 2],
        depth: Option<&wgpu::TextureView>,
        req: &Request,
        mut timing: Option<&mut crate::gfx::pack_timing::PassTiming>,
    ) -> bool {
        self.use_root(req.root);
        self.collect_preloaded();
        self.extra_blocks = req.extras.map(|e| e.blocks.clone()).unwrap_or_default();
        let mut applied = Vec::new();
        for effect in req.effects {
            let id = normalise(effect);
            // A chain still compiling on `preload`'s thread waits for it.
            if self.failed.contains(&id) || applied.contains(&id) || self.pending.contains(&id) {
                continue;
            }
            if !self.chains.contains_key(&id) {
                let empty = Extras::default();
                let extras = req.extras.unwrap_or(&empty);
                let loaded = match Self::load(&self.root, device, queue, &id, extras) {
                    Ok(chain) => chain,
                    Err(e) => {
                        log::warn!("Failed to load post effect {id}: {e}");
                        self.failed.insert(id.clone());
                        None
                    }
                };
                self.chains.insert(id.clone(), loaded);
            }
            if matches!(self.chains.get(&id), Some(Some(_))) {
                applied.push(id);
            }
        }
        if applied.is_empty() {
            return false;
        }
        let format = frame.format().remove_srgb_suffix();
        if self.work.as_ref().is_none_or(|(t, _)| {
            t.size().width != size[0] || t.size().height != size[1] || t.format() != format
        }) {
            self.work = Some(Self::texture(device, format, size));
        }
        if self.staging.as_ref().is_none_or(|(t, _)| {
            t.size().width != size[0] || t.size().height != size[1] || t.format() != format
        }) {
            self.staging = Some(Self::texture(device, format, size));
        }
        queue.write_buffer(
            &self.globals,
            0,
            &req.globals.bytes(size, req.menu_blur_radius as i32),
        );
        if self.blit.is_none() {
            let pass = Pass::new(device, "vs_quad", "fs_blit", [(0, false); 2], 0);
            queue.write_buffer(&pass.vs_block, 0, &[0; BLOCK_BYTES]);
            queue.write_buffer(
                &pass.fs_block,
                0,
                &[1.0f32; 32].map(f32::to_le_bytes).concat(),
            );
            self.blit = Some(pass);
        }
        let copy_size = wgpu::Extent3d {
            width: size[0],
            height: size[1],
            depth_or_array_layers: 1,
        };
        let work = self.work.take().expect("made above");
        let staging = self.staging.take().expect("made above");
        let blit = self.blit.take().expect("made above");
        // The chains see GL's rows: flip the frame in, and back out below.
        encoder.copy_texture_to_texture(
            frame.as_image_copy(),
            staging.0.as_image_copy(),
            copy_size,
        );
        self.run_pass(
            device,
            queue,
            encoder,
            &blit,
            [(&staging.1, size), (&staging.1, size)],
            (&work.1, size),
            0.0,
            format,
            timing.as_deref_mut(),
        );
        self.staging = Some(staging);
        if let Some(view) = depth {
            self.gl_depth(device, encoder, view, size);
        }
        let gl_depth = self.gl_depth_target.take();
        let depth = depth.and(gl_depth.as_ref().map(|(_, v)| v));
        for id in &applied {
            let mut chain = self.chains.remove(id).flatten().expect("loaded above");
            self.run_chain(
                device,
                queue,
                encoder,
                &work.1,
                &mut chain,
                size,
                depth,
                req.menu_blur_radius,
                format,
                timing.as_deref_mut(),
            );
            self.chains.insert(id.clone(), Some(chain));
        }
        // The frame, as the chains left it.
        self.run_pass(
            device,
            queue,
            encoder,
            &blit,
            [(&work.1, size), (&work.1, size)],
            (target, size),
            0.0,
            format,
            timing,
        );
        self.blit = Some(blit);
        self.work = Some(work);
        self.gl_depth_target = gl_depth;
        true
    }

    /// Copies `depth` (the frame's) into `gl_depth_target` with GL's rows, at `size`.
    fn gl_depth(
        &mut self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        depth: &wgpu::TextureView,
        size: [u32; 2],
    ) {
        let (layout, pipeline) = self.gl_depth.get_or_insert_with(|| {
            let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("Post effect GL depth"),
                source: wgpu::ShaderSource::Wgsl(GL_DEPTH_WGSL.into()),
            });
            let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("Post effect GL depth"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Depth,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                }],
            });
            let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("Post effect GL depth"),
                bind_group_layouts: &[Some(&layout)],
                immediate_size: 0,
            });
            let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("Post effect GL depth"),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &module,
                    entry_point: Some("vs"),
                    compilation_options: Default::default(),
                    buffers: &[],
                },
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some("fs"),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::TextureFormat::R32Float.into())],
                }),
                primitive: Default::default(),
                depth_stencil: None,
                multisample: Default::default(),
                multiview_mask: None,
                cache: None,
            });
            (layout, pipeline)
        });
        if self
            .gl_depth_target
            .as_ref()
            .is_none_or(|(t, _)| t.size().width != size[0] || t.size().height != size[1])
        {
            let texture = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("Post effect GL depth"),
                size: wgpu::Extent3d {
                    width: size[0],
                    height: size[1],
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::R32Float,
                usage: wgpu::TextureUsages::TEXTURE_BINDING
                    | wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            });
            let view = texture.create_view(&Default::default());
            self.gl_depth_target = Some((texture, view));
        }
        let (_, target) = self.gl_depth_target.as_ref().expect("made above");
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Post effect GL depth"),
            layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(depth),
            }],
        });
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Post effect GL depth"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.draw(0..3, 0..1);
    }

    #[allow(clippy::too_many_arguments)]
    fn run_chain(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        main: &wgpu::TextureView,
        chain: &mut Chain,
        size: [u32; 2],
        main_depth: Option<&wgpu::TextureView>,
        menu_radius: f32,
        format: wgpu::TextureFormat,
        mut timing: Option<&mut crate::gfx::pack_timing::PassTiming>,
    ) {
        for pass in &mut chain.passes {
            if let Some(translated) = &mut pass.translated {
                translated.ensure_pipeline(device, format);
            }
        }
        let sizes: Vec<[u32; 2]> = chain
            .targets
            .iter()
            .map(|(_, t)| [t.width.unwrap_or(size[0]), t.height.unwrap_or(size[1])])
            .collect();
        // Internal targets at their size (`addTempTarget`), cleared to their
        // colour when they are made; a persistent one only then.
        let remade = chain.size != size || chain.textures.len() + 1 != chain.targets.len();
        if remade {
            chain.size = size;
            chain.textures = sizes[1..]
                .iter()
                .map(|s| Self::texture(device, format, *s))
                .collect();
            let mut wanted = vec![false; chain.targets.len()];
            for r in chain.passes.iter().flat_map(|p| &p.refs) {
                if let Src::Target { index, depth: true } = r.src {
                    wanted[index] = true;
                }
            }
            chain.depths = wanted
                .iter()
                .zip(&sizes)
                .map(|(wanted, s)| {
                    wanted.then(|| {
                        let texture = device.create_texture(&wgpu::TextureDescriptor {
                            label: Some("Post effect depth"),
                            size: wgpu::Extent3d {
                                width: s[0],
                                height: s[1],
                                depth_or_array_layers: 1,
                            },
                            mip_level_count: 1,
                            sample_count: 1,
                            dimension: wgpu::TextureDimension::D2,
                            format: wgpu::TextureFormat::Depth32Float,
                            usage: wgpu::TextureUsages::TEXTURE_BINDING
                                | wgpu::TextureUsages::RENDER_ATTACHMENT,
                            view_formats: &[],
                        });
                        let view = texture.create_view(&Default::default());
                        (texture, view)
                    })
                })
                .collect();
        }
        // The depth of a target nothing draws depth into stays at the far plane.
        for (i, depth) in chain.depths.iter().enumerate() {
            if let Some((_, view)) = depth
                && !(i == 0 && main_depth.is_some())
            {
                encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("Post effect depth clear"),
                    timestamp_writes: timing.as_deref_mut().and_then(|t| t.writes("Post clear")),
                    color_attachments: &[],
                    depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                        view,
                        depth_ops: Some(wgpu::Operations {
                            load: wgpu::LoadOp::Clear(1.0),
                            store: wgpu::StoreOp::Store,
                        }),
                        stencil_ops: None,
                    }),
                    ..Default::default()
                });
            }
        }
        for (i, (_, t)) in chain.targets.iter().enumerate().skip(1) {
            if remade || !t.persistent {
                let c = t.clear.map(f64::from);
                encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("Post effect target clear"),
                    timestamp_writes: timing.as_deref_mut().and_then(|t| t.writes("Post clear")),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &chain.textures[i - 1].1,
                        resolve_target: None,
                        depth_slice: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color {
                                r: c[0],
                                g: c[1],
                                b: c[2],
                                a: c[3],
                            }),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    ..Default::default()
                });
            }
        }
        let chain = &*chain;
        let view = |i: usize| {
            if i == 0 {
                main
            } else {
                &chain.textures[i - 1].1
            }
        };
        let depth_view = |i: usize| match (i, main_depth) {
            (0, Some(depth)) => depth,
            _ => &chain.depths[i].as_ref().expect("made for the pass").1,
        };
        for pass in &chain.passes {
            if let Some(translated) = &pass.translated {
                let inputs: Vec<(&wgpu::TextureView, [u32; 2])> = pass
                    .refs
                    .iter()
                    .map(|r| match r.src {
                        Src::Target {
                            index,
                            depth: false,
                        } => (view(index), sizes[index]),
                        Src::Target { index, depth: true } => (depth_view(index), sizes[index]),
                        Src::Image(i) => (&chain.images[i].1, chain.images[i].2),
                    })
                    .collect();
                self.draw_translated(
                    device,
                    queue,
                    encoder,
                    pass,
                    translated,
                    &inputs,
                    (view(pass.output), sizes[pass.output]),
                    format,
                    timing.as_deref_mut(),
                );
                continue;
            }
            let [a, b] = pass.inputs.map(|(t, _)| (view(t), sizes[t]));
            self.run_pass(
                device,
                queue,
                encoder,
                pass,
                [a, b],
                (view(pass.output), sizes[pass.output]),
                menu_radius,
                format,
                timing.as_deref_mut(),
            );
        }
    }

    /// The draw `PostPass.process` does for a translated pass.
    #[allow(clippy::too_many_arguments)]
    fn draw_translated(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        pass: &Pass,
        translated: &Translated,
        inputs: &[(&wgpu::TextureView, [u32; 2])],
        output: (&wgpu::TextureView, [u32; 2]),
        format: wgpu::TextureFormat,
        timing: Option<&mut crate::gfx::pack_timing::PassTiming>,
    ) {
        let Some(pipeline) = translated.pipelines.get(&format) else {
            return;
        };
        // SamplerInfo: OutSize, then each input's size.
        let sizes = std::iter::once(output.1).chain(inputs.iter().map(|i| i.1));
        let info: Vec<u8> = sizes
            .flat_map(|s| s.map(|v| (v as f32).to_le_bytes()))
            .flatten()
            .collect();
        queue.write_buffer(
            &pass.info,
            0,
            &info[..info.len().min(UNIFORM_BYTES as usize)],
        );
        let mut entries = Vec::new();
        for (binding, block) in &translated.blocks {
            let buffer = match block {
                Block::Info => &pass.info,
                Block::Globals => &self.globals,
                Block::Custom(buffer) => buffer,
                Block::Dynamic(name, buffer) => {
                    if let Some(bytes) = self.extra_blocks.get(name) {
                        let n = bytes.len().min(UNIFORM_BYTES as usize) & !3;
                        queue.write_buffer(buffer, 0, &bytes[..n]);
                    }
                    buffer
                }
            };
            entries.push(wgpu::BindGroupEntry {
                binding: *binding,
                resource: buffer.as_entire_binding(),
            });
        }
        for (binding, slot) in &translated.samplers {
            let ref_ = &pass.refs[*slot];
            let depth = matches!(ref_.src, Src::Target { depth: true, .. });
            entries.push(wgpu::BindGroupEntry {
                binding: *binding,
                resource: wgpu::BindingResource::TextureView(inputs[*slot].0),
            });
            entries.push(wgpu::BindGroupEntry {
                binding: binding + 1,
                resource: wgpu::BindingResource::Sampler(if ref_.bilinear && !depth {
                    &self.bilinear
                } else {
                    &self.nearest
                }),
            });
        }
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Post effect pass"),
            layout: &translated.layout,
            entries: &entries,
        });
        let mut rp = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Post effect pass"),
            timestamp_writes: timing.and_then(|t| t.writes("Post effect")),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: output.0,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        rp.set_pipeline(pipeline);
        rp.set_bind_group(0, &group, &[]);
        rp.draw(0..3, 0..1);
    }

    /// The draw `PostPass.process` does: one fullscreen triangle.
    #[allow(clippy::too_many_arguments)]
    fn run_pass(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        pass: &Pass,
        inputs: [(&wgpu::TextureView, [u32; 2]); 2],
        output: (&wgpu::TextureView, [u32; 2]),
        menu_radius: f32,
        format: wgpu::TextureFormat,
        timing: Option<&mut crate::gfx::pack_timing::PassTiming>,
    ) {
        // SamplerInfo: OutSize, then each input's size.
        let info = [
            output.1[0] as f32,
            output.1[1] as f32,
            inputs[0].1[0] as f32,
            inputs[0].1[1] as f32,
            inputs[1].1[0] as f32,
            inputs[1].1[1] as f32,
            menu_radius,
            0.0,
        ];
        queue.write_buffer(&pass.info, 0, &info.map(f32::to_le_bytes).concat());
        self.pipeline(device, (pass.vs, pass.fs), format);
        let Some(pipeline) = self.pipelines.get(&(pass.vs, pass.fs, format)) else {
            return;
        };
        let sampler = |bilinear| {
            if bilinear {
                &self.bilinear
            } else {
                &self.nearest
            }
        };
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Post effect pass"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: pass.info.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: pass.vs_block.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: pass.fs_block.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::TextureView(inputs[0].0),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: wgpu::BindingResource::Sampler(sampler(pass.inputs[0].1)),
                },
                wgpu::BindGroupEntry {
                    binding: 5,
                    resource: wgpu::BindingResource::TextureView(inputs[1].0),
                },
                wgpu::BindGroupEntry {
                    binding: 6,
                    resource: wgpu::BindingResource::Sampler(sampler(pass.inputs[1].1)),
                },
            ],
        });
        let mut rp = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Post effect pass"),
            timestamp_writes: timing.and_then(|t| t.writes("Post effect")),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: output.0,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        rp.set_pipeline(pipeline);
        rp.set_bind_group(0, &group, &[]);
        rp.draw(0..3, 0..1);
    }
}

impl Pass {
    fn new(
        device: &wgpu::Device,
        vs: &'static str,
        fs: &'static str,
        inputs: [(usize, bool); 2],
        output: usize,
    ) -> Self {
        let buffer = |label, size| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        Pass {
            vs,
            fs,
            inputs,
            output,
            info: buffer("Post effect sampler info", UNIFORM_BYTES),
            vs_block: buffer("Post effect vertex uniforms", BLOCK_BYTES as u64),
            fs_block: buffer("Post effect fragment uniforms", BLOCK_BYTES as u64),
            refs: Vec::new(),
            translated: None,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    /// 1.21.1's own `shaders/post/invert.json`, verbatim.
    const INVERT: &str = r#"{
    "targets": [
        "swap"
    ],
    "passes": [
        {
            "name": "invert",
            "intarget": "minecraft:main",
            "outtarget": "swap",
            "uniforms": [
                {
                    "name": "InverseAmount",
                    "values": [ 0.8 ]
                }
            ]
        },
        {
            "name": "blit",
            "intarget": "swap",
            "outtarget": "minecraft:main"
        }
    ]
}"#;

    /// 1.21.1's own `shaders/program/invert.json`, verbatim.
    const INVERT_PROGRAM: &str = r#"{
    "blend": {
        "func": "add",
        "srcrgb": "one",
        "dstrgb": "zero"
    },
    "vertex": "blit",
    "fragment": "invert",
    "attributes": [ "Position" ],
    "samplers": [
        { "name": "DiffuseSampler" }
    ],
    "uniforms": [
        { "name": "ProjMat",       "type": "matrix4x4", "count": 16, "values": [ 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0 ] },
        { "name": "InSize",        "type": "float",     "count": 2,  "values": [ 1.0, 1.0 ] },
        { "name": "OutSize",       "type": "float",     "count": 2,  "values": [ 1.0, 1.0 ] },
        { "name": "InverseAmount", "type": "float",     "count": 1,  "values": [ 0.0 ] }
    ]
}"#;

    /// 1.21.1's own `shaders/program/blit.json`, verbatim.
    const BLIT_PROGRAM: &str = r#"{
    "blend": {
        "func": "add",
        "srcrgb": "srcalpha",
        "dstrgb": "1-srcalpha"
    },
    "vertex": "blit",
    "fragment": "blit",
    "attributes": [ "Position" ],
    "samplers": [
        { "name": "DiffuseSampler" }
    ],
    "uniforms": [
        { "name": "ProjMat",       "type": "matrix4x4", "count": 16, "values": [ 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0 ] },
        { "name": "OutSize",       "type": "float",     "count": 2,  "values": [ 1.0, 1.0 ] },
        { "name": "ColorModulate", "type": "float",     "count": 4,  "values": [ 1.0, 1.0, 1.0, 1.0 ] }
    ]
}"#;

    /// 1.21.1's own `shaders/program/box_blur.json`, verbatim.
    const BOX_BLUR_PROGRAM: &str = r#"{
    "blend": {
        "func": "add",
        "srcrgb": "one",
        "dstrgb": "zero"
    },
    "vertex": "blur",
    "fragment": "box_blur",
    "attributes": [ "Position" ],
    "samplers": [
        { "name": "DiffuseSampler" }
    ],
    "uniforms": [
        { "name": "ProjMat",          "type": "matrix4x4", "count": 16, "values": [ 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0 ] },
        { "name": "InSize",           "type": "float",     "count": 2,  "values": [ 1.0, 1.0 ] },
        { "name": "OutSize",          "type": "float",     "count": 2,  "values": [ 1.0, 1.0 ] },
        { "name": "BlurDir",          "type": "float",     "count": 2,  "values": [ 1.0, 1.0 ] },
        { "name": "Radius",           "type": "float",     "count": 1,  "values": [ 5.0 ] },
        { "name": "RadiusMultiplier", "type": "float",     "count": 1,  "values": [ 1.0 ] }
    ]
}"#;

    /// 1.21.1's `invert.json` as the port reads it, then the `blit` back.
    const INVERT_THEN_BLIT: &str = r#"{
        "targets": [ "swap" ],
        "passes": [
            { "name": "invert", "intarget": "minecraft:main", "outtarget": "swap",
              "uniforms": [ { "name": "InverseAmount", "values": [ 1.0 ] } ] },
            { "name": "blit", "intarget": "swap", "outtarget": "minecraft:main",
              "uniforms": [ { "name": "ColorModulate", "values": [ 1.0, 0.0, 0.5, 1.0 ] } ] }
        ]
    }"#;

    #[test]
    fn shaders_validate() {
        let module = naga::front::wgsl::parse_str(include_str!("post_chain.wgsl")).unwrap();
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::all(),
        )
        .validate(&module)
        .unwrap();
    }

    #[test]
    fn a_chain_is_read_like_postchain() {
        let config = Config::parse(INVERT).unwrap();
        // Ids without a namespace are minecraft's.
        assert_eq!(
            config.targets,
            [Target {
                name: "minecraft:swap".into(),
                width: None,
                height: None,
            }]
        );
        assert_eq!(config.passes.len(), 2);
        assert_eq!(config.passes[0].program, "minecraft:invert");
        assert_eq!(config.passes[0].input, "minecraft:main");
        assert_eq!(config.passes[0].output, "minecraft:swap");
        assert!(!config.passes[0].linear);
        assert!(config.passes[0].aux.is_empty());
        assert_eq!(config.passes[0].uniforms["InverseAmount"], [0.8]);
        assert_eq!(config.passes[1].program, "minecraft:blit");
        assert!(config.passes[1].uniforms.is_empty());
        // Only the frame is outside the chain.
        assert_eq!(config.external_targets(), HashSet::from(["minecraft:main"]));
    }

    #[test]
    fn a_program_is_read_like_effectinstance() {
        let program = Program::parse(INVERT_PROGRAM, "minecraft:invert").unwrap();
        assert_eq!(program.vertex, "minecraft:program/blit");
        assert_eq!(program.fragment, "minecraft:program/invert");
        assert_eq!(program.samplers, ["DiffuseSampler"]);
        assert_eq!(program.uniforms["InverseAmount"], Uniform::Float(0.0));
        assert_eq!(program.uniforms["InSize"], Uniform::Vec2([1.0, 1.0]));
        assert!(matches!(program.uniforms["ProjMat"], Uniform::Matrix(_)));
        let program = Program::parse(BOX_BLUR_PROGRAM, "minecraft:box_blur").unwrap();
        assert_eq!(program.vertex, "minecraft:program/blur");
        assert_eq!(program.uniforms["BlurDir"], Uniform::Vec2([1.0, 1.0]));
        assert_eq!(program.uniforms["Radius"], Uniform::Float(5.0));
        // A chain's values sit over the defaults, by name.
        let config = Config::parse(
            r#"{"passes":[{"name":"box_blur","intarget":"minecraft:main","outtarget":"swap",
                "uniforms":[{"name":"BlurDir","values":[0.0,1.0]}]}]}"#,
        )
        .unwrap();
        let merged = Config::merged_uniforms(&program, &config.passes[0]).unwrap();
        assert_eq!(merged["BlurDir"], Uniform::Vec2([0.0, 1.0]));
        assert_eq!(merged["Radius"], Uniform::Float(5.0));
        // No values leaves the default; a uniform the program does not
        // declare is refused, as `parseUniformNode` refuses it.
        let config = Config::parse(
            r#"{"passes":[{"name":"box_blur","intarget":"minecraft:main","outtarget":"swap",
                "uniforms":[{"name":"BlurDir","values":[]}]}]}"#,
        )
        .unwrap();
        assert_eq!(
            Config::merged_uniforms(&program, &config.passes[0]).unwrap()["BlurDir"],
            Uniform::Vec2([1.0, 1.0])
        );
        let config = Config::parse(
            r#"{"passes":[{"name":"box_blur","intarget":"minecraft:main","outtarget":"swap",
                "uniforms":[{"name":"Nope","values":[1.0]}]}]}"#,
        )
        .unwrap();
        assert!(Config::merged_uniforms(&program, &config.passes[0]).is_err());
    }

    #[test]
    fn targets_are_read_like_parsetargetnode() {
        let config =
            Config::parse(r#"{"targets":["a",{"name":"b","width":16,"height":8}]}"#).unwrap();
        assert_eq!(
            config.targets,
            [
                Target {
                    name: "minecraft:a".into(),
                    width: None,
                    height: None,
                },
                Target {
                    name: "minecraft:b".into(),
                    width: Some(16),
                    height: Some(8),
                },
            ]
        );
        // A duplicate target is refused, as `parseTargetNode` refuses it.
        assert!(Config::parse(r#"{"targets":["a","a"]}"#).is_err());
        assert!(Config::parse(r#"{"targets":[{"width":16}]}"#).is_err());
        assert!(Config::parse(r#"{"targets":[{"name":"a","width":0}]}"#).is_err());
    }

    #[test]
    fn passes_are_checked() {
        let pass = |body: &str| {
            format!(
                r#"{{"passes":[{{"name":"p","intarget":"minecraft:main","outtarget":"o",{body}}}]}}"#
            )
        };
        // A pass needs its program and targets.
        assert!(
            Config::parse(r#"{"passes":[{"intarget":"minecraft:main","outtarget":"o"}]}"#).is_err()
        );
        assert!(Config::parse(r#"{"passes":[{"name":"p","outtarget":"o"}]}"#).is_err());
        assert!(Config::parse(r#"{"passes":[{"name":"p","intarget":"minecraft:main"}]}"#).is_err());
        // An auxtarget needs a name and an id; a `:depth` id reads a depth buffer.
        assert!(Config::parse(&pass(r#""auxtargets":[{"id":"swap"}]"#)).is_err());
        let config = Config::parse(&pass(
            r#""auxtargets":[{"name":"BlurSampler","id":"swap:depth"}]"#,
        ))
        .unwrap();
        assert_eq!(
            config.passes[0].aux,
            [Aux {
                name: "BlurSampler".into(),
                id: "minecraft:swap".into(),
                depth: true,
                width: None,
                height: None,
                bilinear: None,
            }]
        );
        // A texture auxtarget needs its size and its bilinear when the pass
        // loads (`parsePassNode` reads both, or throws).
        let index = |name: &str| {
            if name == "minecraft:main" {
                Some(0)
            } else {
                None
            }
        };
        let config = Config::parse(&pass(
            r#""auxtargets":[{"name":"T","id":"minecraft:textures/effect/t.png","width":1,"height":1,"bilinear":true}]"#,
        ))
        .unwrap();
        assert!(PostEffects::inputs(0, &config.passes[0], &index).is_ok());
        let config = Config::parse(&pass(
            r#""auxtargets":[{"name":"T","id":"minecraft:textures/effect/t.png","bilinear":true}]"#,
        ))
        .unwrap();
        assert!(PostEffects::inputs(0, &config.passes[0], &index).is_err());
        let config = Config::parse(&pass(
            r#""auxtargets":[{"name":"T","id":"minecraft:textures/effect/t.png","width":1,"height":1}]"#,
        ))
        .unwrap();
        assert!(PostEffects::inputs(0, &config.passes[0], &index).is_err());
        // A depth auxtarget needs its target to exist.
        let config =
            Config::parse(&pass(r#""auxtargets":[{"name":"D","id":"nope:depth"}]"#)).unwrap();
        assert!(PostEffects::inputs(0, &config.passes[0], &index).is_err());
        // A uniform has at most four values.
        assert!(
            Config::parse(&pass(
                r#""uniforms":[{"name":"U","values":[1.0,2.0,3.0,4.0,5.0]}]"#
            ))
            .is_err()
        );
        // `use_linear_filter` is the pass's filter mode.
        let config = Config::parse(&pass(r#""use_linear_filter":true"#)).unwrap();
        assert!(config.passes[0].linear);
    }

    #[test]
    fn blocks_are_packed_as_std140() {
        // BlurConfig { vec2 BlurDir; float Radius }.
        let block = pack_block(&[Uniform::Vec2([1.0, 0.0]), Uniform::Float(7.0)]).unwrap();
        let words: Vec<f32> = block
            .chunks(4)
            .map(|c| f32::from_le_bytes(c.try_into().unwrap()))
            .collect();
        assert_eq!(words[..3], [1.0, 0.0, 7.0]);
        // ColorConfig { vec3, vec3, vec3 }: each starts on 16 bytes.
        let block = pack_block(&[
            Uniform::Vec3([1.0, 2.0, 3.0]),
            Uniform::Vec3([4.0, 5.0, 6.0]),
        ])
        .unwrap();
        let words: Vec<f32> = block
            .chunks(4)
            .map(|c| f32::from_le_bytes(c.try_into().unwrap()))
            .collect();
        assert_eq!(words[..7], [1.0, 2.0, 3.0, 0.0, 4.0, 5.0, 6.0]);
        // RotScaleConfig { vec2, vec2, float }.
        let block = pack_block(&[
            Uniform::Vec2([1.0, 2.0]),
            Uniform::Vec2([3.0, 4.0]),
            Uniform::Float(5.0),
        ])
        .unwrap();
        let words: Vec<f32> = block
            .chunks(4)
            .map(|c| f32::from_le_bytes(c.try_into().unwrap()))
            .collect();
        assert_eq!(words[..5], [1.0, 2.0, 3.0, 4.0, 5.0]);
        assert!(pack_block(&[Uniform::Matrix([0.0; 16]); 3]).is_err());
    }

    fn device() -> Option<(wgpu::Device, wgpu::Queue)> {
        let instance = crate::gfx::test_gpu::instance();
        let adapter = pollster::block_on(instance.request_adapter(&Default::default())).ok()?;
        pollster::block_on(adapter.request_device(&Default::default())).ok()
    }

    fn scratch(name: &str, json: &str) -> PathBuf {
        let root =
            std::env::temp_dir().join(format!("horizon-post-chain-{}-{name}", std::process::id()));
        let dir = root.join("assets/minecraft/shaders/post");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(format!("{name}.json")), json).unwrap();
        let programs = root.join("assets/minecraft/shaders/program");
        std::fs::create_dir_all(&programs).unwrap();
        std::fs::write(programs.join("invert.json"), INVERT_PROGRAM).unwrap();
        std::fs::write(programs.join("blit.json"), BLIT_PROGRAM).unwrap();
        std::fs::write(programs.join("box_blur.json"), BOX_BLUR_PROGRAM).unwrap();
        root
    }

    fn run(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        effects: &mut PostEffects,
        root: &Path,
        names: &[String],
    ) -> (bool, [u8; 4]) {
        let frame = device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width: 8,
                height: 4,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = frame.create_view(&Default::default());
        let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let mut encoder = device.create_command_encoder(&Default::default());
        // The frame drawn so far: (0.2, 0.4, 0.6).
        encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: None,
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: 0.2,
                        g: 0.4,
                        b: 0.6,
                        a: 1.0,
                    }),
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        let ran = effects.apply(
            device,
            queue,
            &mut encoder,
            &frame,
            &view,
            [8, 4],
            None,
            &Request {
                effects: names,
                root,
                menu_blur_radius: 5.0,
                globals: Globals::default(),
                extras: None,
            },
            None,
        );
        let buffer = crate::gfx::copy_frame(device, &mut encoder, &frame, [8, 4]);
        queue.submit([encoder.finish()]);
        if let Some(error) = pollster::block_on(scope.pop()) {
            panic!("{error}");
        }
        buffer.map_async(wgpu::MapMode::Read, .., |r| r.unwrap());
        device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
        let data = buffer.get_mapped_range(..).unwrap();
        (ran, [data[0], data[1], data[2], data[3]])
    }

    /// The chain runs over the frame and the result lands on it: invert into
    /// `swap`, then a blit modulated by (1, 0, 0.5, 1) back onto the frame.
    #[test]
    fn a_chain_draws_onto_the_frame() {
        let Some((device, queue)) = device() else {
            return;
        };
        let root = scratch("invert_then_blit", INVERT_THEN_BLIT);
        let mut effects = PostEffects::new(&device);
        let names = ["minecraft:invert_then_blit".to_owned()];
        let (ran, px) = run(&device, &queue, &mut effects, &root, &names);
        assert!(ran);
        // (0.8, 0.6, 0.4) * (1, 0, 0.5): 204, 0, 51.
        let near = |a: u8, b: u8| a.abs_diff(b) <= 2;
        assert!(
            near(px[0], 204) && px[1] == 0 && near(px[2], 51) && px[3] == 255,
            "{px:?}"
        );
        // A second frame is the same (the chain and its targets are reused).
        let (_, again) = run(&device, &queue, &mut effects, &root, &names);
        assert_eq!(again, px);
        // Missing chains and a chain that does not load change nothing.
        let (ran, px) = run(
            &device,
            &queue,
            &mut effects,
            &root,
            &["minecraft:nothing".to_owned()],
        );
        assert!(!ran);
        assert!(
            near(px[0], 51) && near(px[1], 102) && near(px[2], 153),
            "{px:?}"
        );
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_chain_naming_an_unknown_shader_fails_once() {
        let Some((device, queue)) = device() else {
            return;
        };
        let root = scratch(
            "unknown",
            r#"{"passes":[{"name":"nope","intarget":"minecraft:main","outtarget":"minecraft:main"}]}"#,
        );
        let mut effects = PostEffects::new(&device);
        let names = ["minecraft:unknown".to_owned()];
        assert!(!run(&device, &queue, &mut effects, &root, &names).0);
        assert!(effects.failed.contains("minecraft:unknown"));
        std::fs::remove_dir_all(root).unwrap();
    }

    /// Renders `names` over a frame whose top half is red and bottom half green,
    /// returning the pixel rows 0 and 3 of the 8x4 result.
    fn run_halves(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        effects: &mut PostEffects,
        root: &Path,
        names: &[String],
    ) -> [[u8; 4]; 2] {
        let frame = device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width: 8,
                height: 4,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::COPY_SRC
                | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let mut pixels = Vec::new();
        for y in 0..4 {
            for _ in 0..8 {
                pixels.extend_from_slice(if y < 2 {
                    &[255, 0, 0, 255]
                } else {
                    &[0, 255, 0, 255]
                });
            }
        }
        queue.write_texture(
            frame.as_image_copy(),
            &pixels,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(32),
                rows_per_image: Some(4),
            },
            frame.size(),
        );
        let view = frame.create_view(&Default::default());
        let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let mut encoder = device.create_command_encoder(&Default::default());
        assert!(effects.apply(
            device,
            queue,
            &mut encoder,
            &frame,
            &view,
            [8, 4],
            None,
            &Request {
                effects: names,
                root,
                menu_blur_radius: 0.0,
                globals: Globals::default(),
                extras: None,
            },
            None,
        ));
        let buffer = crate::gfx::copy_frame(device, &mut encoder, &frame, [8, 4]);
        queue.submit([encoder.finish()]);
        if let Some(error) = pollster::block_on(scope.pop()) {
            panic!("{error}");
        }
        buffer.map_async(wgpu::MapMode::Read, .., |r| r.unwrap());
        device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
        let data = buffer.get_mapped_range(..).unwrap();
        let row = |y: usize| {
            let at = y * 256;
            [data[at], data[at + 1], data[at + 2], data[at + 3]]
        };
        [row(0), row(3)]
    }

    /// Frame orientation survives a chain through an intermediate target.
    #[test]
    fn a_chain_keeps_the_frame_upright() {
        let Some((device, queue)) = device() else {
            return;
        };
        let root = scratch(
            "upright",
            r#"{"targets":["swap"],"passes":[
            {"name":"blit","intarget":"minecraft:main","outtarget":"swap",
             "uniforms":[{"name":"ColorModulate","values":[1.0,1.0,1.0,1.0]}]},
            {"name":"blit","intarget":"swap","outtarget":"minecraft:main",
             "uniforms":[{"name":"ColorModulate","values":[1.0,1.0,1.0,1.0]}]}]}"#,
        );
        let mut effects = PostEffects::new(&device);
        let [top, bottom] = run_halves(
            &device,
            &queue,
            &mut effects,
            &root,
            &["minecraft:upright".to_owned()],
        );
        assert_eq!(top, [255, 0, 0, 255]);
        assert_eq!(bottom, [0, 255, 0, 255]);
        std::fs::remove_dir_all(root).unwrap();
    }

    /// A chain with its own GLSL, a target read twice, a depth input and a
    /// `textures/effect` image: nothing here is one of vanilla's shaders.
    #[test]
    fn a_chain_runs_its_own_glsl() {
        let Some((device, queue)) = device() else {
            return;
        };
        let root = scratch(
            "custom",
            r#"{"targets":[{"name":"half","width":4,"height":2}],"passes":[
            {"name":"mine","intarget":"minecraft:main","outtarget":"half",
             "auxtargets":[{"name":"DepthSampler","id":"minecraft:main:depth"},
                           {"name":"TintSampler","id":"minecraft:textures/effect/tint.png","width":1,"height":1,"bilinear":true}],
             "uniforms":[{"name":"Scale","values":[0.5]}]},
            {"name":"mine","intarget":"half","outtarget":"minecraft:main",
             "auxtargets":[{"name":"DepthSampler","id":"half:depth"},
                           {"name":"TintSampler","id":"minecraft:textures/effect/tint.png","width":1,"height":1,"bilinear":true}],
             "uniforms":[{"name":"Scale","values":[1.0]}]}]}"#,
        );
        own_glsl(&root);
        let mut effects = PostEffects::new(&device);
        let [top, bottom] = run_halves(
            &device,
            &queue,
            &mut effects,
            &root,
            &["minecraft:custom".to_owned()],
        );
        // Red (1, 0, 0) * the image (0.5, 1, 1) * 0.5 * depth 1, then again
        // * the image * 1: 0.125.
        let near = |a: u8, b: u8| a.abs_diff(b) <= 3;
        assert!(near(top[0], 32) && top[1] == 0 && top[3] == 255, "{top:?}");
        // Green stays below it: 0.5 * 1 * 1.
        assert!(bottom[0] == 0 && near(bottom[1], 128), "{bottom:?}");
        assert!(effects.failed.is_empty());
        std::fs::remove_dir_all(root).unwrap();
    }

    /// The frame's depth reaches a pass as 1.21.1 keeps it, reverse-Z (the sky
    /// 0, a near pixel close to 1), not as GL's window depth.
    #[test]
    fn a_pass_reads_the_frame_depth_as_it_is() {
        let Some((device, queue)) = device() else {
            return;
        };
        let root = scratch(
            "depth",
            r#"{"targets":["swap"],"passes":[
            {"name":"depth","intarget":"minecraft:main","outtarget":"swap",
             "auxtargets":[{"name":"DepthSampler","id":"minecraft:main:depth"}]},
            {"name":"blit","intarget":"swap","outtarget":"minecraft:main"}]}"#,
        );
        own_glsl(&root);
        std::fs::write(
            root.join("assets/minecraft/shaders/program/depth.fsh"),
            "#version 330\nuniform sampler2D DepthSampler;\nlayout(location = 0) in vec2 texCoord;\n\
             layout(location = 0) out vec4 fragColor;\n\
             void main() { fragColor = vec4(texture(DepthSampler, texCoord).r, 0.0, 0.0, 1.0); }\n",
        )
        .unwrap();
        let size = wgpu::Extent3d {
            width: 8,
            height: 4,
            depth_or_array_layers: 1,
        };
        let texture = |format, usage| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: None,
                size,
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage,
                view_formats: &[],
            })
        };
        let frame = texture(
            wgpu::TextureFormat::Rgba8Unorm,
            wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        );
        let depth = texture(
            wgpu::TextureFormat::Depth32Float,
            wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        );
        let (view, depth_view) = (
            frame.create_view(&Default::default()),
            depth.create_view(&Default::default()),
        );
        let mut encoder = device.create_command_encoder(&Default::default());
        encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: None,
            color_attachments: &[],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &depth_view,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(0.25),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        let mut effects = PostEffects::new(&device);
        let ran = effects.apply(
            &device,
            &queue,
            &mut encoder,
            &frame,
            &view,
            [8, 4],
            Some(&depth_view),
            &Request {
                effects: &["minecraft:depth".to_owned()],
                root: &root,
                menu_blur_radius: 0.0,
                globals: Globals::default(),
                extras: None,
            },
            None,
        );
        let buffer = crate::gfx::copy_frame(&device, &mut encoder, &frame, [8, 4]);
        queue.submit([encoder.finish()]);
        buffer.map_async(wgpu::MapMode::Read, .., |r| r.unwrap());
        device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
        let red = buffer.get_mapped_range(..).unwrap()[0];
        assert!(ran);
        // 0.25 of 255, not 0.75.
        assert!(red.abs_diff(64) <= 1, "{red}");
        std::fs::remove_dir_all(root).unwrap();
    }

    /// The `mine` and `depth` programs of the custom-GLSL tests, and the
    /// `tint` image they read: `program/quad.vsh`, `program/mine.fsh` and
    /// `program/depth.fsh` under `shaders/`.
    fn own_glsl(root: &Path) {
        let shaders = root.join("assets/minecraft/shaders/program");
        std::fs::create_dir_all(&shaders).unwrap();
        for (name, vertex, fragment, samplers, uniforms) in [
            (
                "mine",
                "quad",
                "mine",
                "[{\"name\":\"DiffuseSampler\"},{\"name\":\"DepthSampler\"},{\"name\":\"TintSampler\"}]",
                "[{\"name\":\"Scale\",\"type\":\"float\",\"count\":1,\"values\":[1.0]}]",
            ),
            (
                "depth",
                "quad",
                "depth",
                "[{\"name\":\"DiffuseSampler\"},{\"name\":\"DepthSampler\"}]",
                "[]",
            ),
        ] {
            std::fs::write(
                shaders.join(format!("{name}.json")),
                format!(
                    "{{\"vertex\":\"{vertex}\",\"fragment\":\"{fragment}\",\"samplers\":{samplers},\"uniforms\":{uniforms}}}"
                ),
            )
            .unwrap();
        }
        std::fs::write(
            shaders.join("quad.vsh"),
            "#version 330\nlayout(location = 0) out vec2 texCoord;\nvoid main() {\n  vec2 uv = vec2((gl_VertexIndex << 1) & 2, gl_VertexIndex & 2);\n  gl_Position = vec4(uv * 2.0 - 1.0, 0.0, 1.0);\n  texCoord = uv;\n}\n",
        )
        .unwrap();
        std::fs::write(
            shaders.join("mine.fsh"),
            "#version 330\nuniform sampler2D DiffuseSampler;\nuniform sampler2D DepthSampler;\nuniform sampler2D TintSampler;\n\
             layout(std140) uniform SamplerInfo { vec2 OutSize; vec2 InSize; };\n\
             layout(std140) uniform MineConfig { float Scale; };\n\
             layout(location = 0) in vec2 texCoord;\nlayout(location = 0) out vec4 fragColor;\n\
             void main() {\n  vec4 c = texture(DiffuseSampler, texCoord);\n  float d = texture(DepthSampler, texCoord).r;\n\
               vec4 t = texture(TintSampler, texCoord);\n  fragColor = vec4(c.rgb * t.rgb * Scale * d, 1.0);\n}\n",
        )
        .unwrap();
        // A 1x1 image, (0.5, 1, 1).
        let effect = root.join("assets/minecraft/textures/effect");
        std::fs::create_dir_all(&effect).unwrap();
        let mut png_bytes = Vec::new();
        {
            let mut encoder = png::Encoder::new(&mut png_bytes, 1, 1);
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_depth(png::BitDepth::Eight);
            let mut writer = encoder.write_header().unwrap();
            writer.write_image_data(&[128, 255, 255, 255]).unwrap();
        }
        std::fs::write(effect.join("tint.png"), png_bytes).unwrap();
    }

    /// A chain `preload` loaded arrives with its pipelines compiled on the loading
    /// thread, and runs as one loaded in its frame does.
    #[test]
    fn a_preloaded_chain_arrives_compiled() {
        let Some((device, queue)) = device() else {
            return;
        };
        let root = scratch(
            "preloaded",
            r#"{"targets":[{"name":"half","width":4,"height":2}],"passes":[
            {"name":"mine","intarget":"minecraft:main","outtarget":"half",
             "auxtargets":[{"name":"DepthSampler","id":"minecraft:main:depth"},
                           {"name":"TintSampler","id":"minecraft:textures/effect/tint.png","width":1,"height":1,"bilinear":true}],
             "uniforms":[{"name":"Scale","values":[0.5]}]},
            {"name":"mine","intarget":"half","outtarget":"minecraft:main",
             "auxtargets":[{"name":"DepthSampler","id":"half:depth"},
                           {"name":"TintSampler","id":"minecraft:textures/effect/tint.png","width":1,"height":1,"bilinear":true}],
             "uniforms":[{"name":"Scale","values":[1.0]}]}]}"#,
        );
        own_glsl(&root);
        let mut effects = PostEffects::new(&device);
        let format = wgpu::TextureFormat::Rgba8Unorm;
        effects.preload(&device, &queue, &root, &["minecraft:preloaded"], format);
        assert!(effects.pending.contains("minecraft:preloaded"));
        let started = std::time::Instant::now();
        while !effects.pending.is_empty() {
            assert!(started.elapsed().as_secs() < 60, "the chain never arrived");
            std::thread::sleep(std::time::Duration::from_millis(1));
            effects.collect_preloaded();
        }
        let chain = effects.chains["minecraft:preloaded"]
            .as_ref()
            .expect("loaded");
        assert!(chain.passes.iter().all(|pass| {
            pass.translated
                .as_ref()
                .is_some_and(|t| t.pipelines.contains_key(&format))
        }));
        let [top, bottom] = run_halves(
            &device,
            &queue,
            &mut effects,
            &root,
            &["minecraft:preloaded".to_owned()],
        );
        let near = |a: u8, b: u8| a.abs_diff(b) <= 3;
        assert!(near(top[0], 32) && top[1] == 0 && top[3] == 255, "{top:?}");
        assert!(bottom[0] == 0 && near(bottom[1], 128), "{bottom:?}");
        std::fs::remove_dir_all(root).unwrap();
    }

    /// Vanilla's own chains run on the GPU without a validation error (skipped
    /// without the prepared resources). 1.21.1's GLSL declares its uniforms one
    /// by one, so it does not translate: the chains run on the stand-ins.
    #[test]
    fn vanilla_chains_run() {
        let Some((device, queue)) = device() else {
            return;
        };
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.local/horizon-client/1.21.1");
        if !root
            .join("assets/minecraft/shaders/post/invert.json")
            .exists()
        {
            return;
        }
        for name in ["blur", "creeper", "invert", "spider"] {
            let mut effects = PostEffects::new(&device);
            run_halves(
                &device,
                &queue,
                &mut effects,
                &root,
                &[format!("minecraft:{name}")],
            );
            assert!(effects.failed.is_empty(), "{name}");
            // The chain ran on the stand-ins, not the resources' own GLSL.
            let chain = effects.chains[&format!("minecraft:{name}")]
                .as_ref()
                .unwrap();
            assert!(
                chain.passes.iter().all(|p| p.translated.is_none()),
                "{name}"
            );
        }
    }

    #[test]
    fn vanilla_chains_load() {
        let Some((device, queue)) = device() else {
            return;
        };
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.local/horizon-client/1.21.1");
        if !root
            .join("assets/minecraft/shaders/post/invert.json")
            .exists()
        {
            return;
        }
        for name in ["blur", "creeper", "invert", "spider"] {
            let id = format!("minecraft:{name}");
            assert!(
                PostEffects::load(&root, &device, &queue, &id, &Extras::default())
                    .unwrap()
                    .is_some(),
                "{id}"
            );
        }
        // entity_outline and transparency need stand-ins their programs have
        // none of (entity_sobel, entity_outline_box_blur, transparency).
        for name in ["entity_outline", "transparency"] {
            assert!(
                PostEffects::load(
                    &root,
                    &device,
                    &queue,
                    &format!("minecraft:{name}"),
                    &Extras::default()
                )
                .is_err(),
                "{name}"
            );
        }
    }
}
