# Vendored forks (`third_party/`)

These three crates are vendored here instead of taken from crates.io, because
each carries a fix Horizon needs that no release has. They are patched in
through `[patch.crates-io]` in the workspace `Cargo.toml`.

To re-verify a fork against its base: download the published crate of the
base version from crates.io and diff it against the folder here. Only the
files listed under each fork below should differ, plus the packaging files
a vendored copy drops (`Cargo.toml.orig`, `Cargo.lock`,
`.cargo_vcs_info.json`, `.gitignore`, `CHANGELOG.md`, examples).

## `naga` 30.0.1

- Upstream: <https://github.com/gfx-rs/wgpu> (`naga/` in that repo)
- Base commit: `40f4a34ebaf56f9a046231f54125ad046239d3f3` (the `v30.0.1`
  release, 2026-08-21)
- Base version: the published `naga` 30.0.1 crate
- The fork's changes (12 files): the GLSL-frontend fixes shader packs
  need — `src/front/glsl/{builtins,context,functions,mod,parser/{declarations,functions,types},parser_tests,types,variables}.rs`,
  `src/front/mod.rs`, `src/proc/constant_evaluator.rs`.

## `wgpu-hal` 30.0.1

- Upstream: <https://github.com/gfx-rs/wgpu> (`wgpu-hal/` in that repo)
- Base commit: `40f4a34ebaf56f9a046231f54125ad046239d3f3` (the `v30.0.1`
  release, 2026-08-21)
- Base version: the published `wgpu-hal` 30.0.1 crate
- The fork's changes (15 files + 1 new): Horizon's graphics-backend
  patches — a DX12 shader disk cache (`src/dx12/disk_cache.rs`, new;
  FXC takes ~2.6 s to compile the ~65 pipelines on every start),
  indirect-dispatch support on desktop GL 4.0+ / GLES 3.1+, and fixes
  across the DX12, GLES, Metal and Vulkan backends
  (`src/dx12/{device,mod,shader_compilation}.rs`,
  `src/gles/{adapter,command,egl,mod,queue}.rs`,
  `src/metal/{adapter,device,mod,surface}.rs`,
  `src/vulkan/{descriptor,swapchain/native}.rs`; `Cargo.toml` only loses
  its `[[example]]` sections).
- `ordered-float` is narrowed to `>=5.5, <6.0` here (upstream's range is
  `>=3, <6.0`); pin it exactly when this fork is next rebased.

## `libmimalloc-sys` 0.1.49

- Upstream: <https://github.com/purpleprotocol/mimalloc_rust>
  (`libmimalloc-sys/`)
- Base commit: `abcd2be6171e89190f8087fcaccf001d8bd5bc96` (2026-05-22)
- Base version: the published `libmimalloc-sys` 0.1.49 crate
- The fork's changes (2 files): `build.rs` (vendors only mimalloc v3;
  the v2 feature is refused) and
  `c_src/mimalloc/v3/include/mimalloc/bits.h` (the POPCNT fix: MSVC's
  `__popcnt` is the POPCNT instruction whatever the target, which x64
  CPUs before Nehalem (Core 2) and AMD K8 lack, so the game died before
  main on them; upstream checks the CPUID bit at each call instead,
  microsoft/mimalloc#1291).
