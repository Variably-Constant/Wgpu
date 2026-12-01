<div align="center">

# Wgpu

**GPU compute, offscreen rendering and shader tools for PowerShell, with wgpu compiled in.**

[![PowerShell Gallery](https://img.shields.io/powershellgallery/v/Wgpu?style=flat-square)](https://www.powershellgallery.com/packages/Wgpu)
[![crates.io](https://img.shields.io/crates/v/wgpu-pwsh?style=flat-square)](https://crates.io/crates/wgpu-pwsh)
[![Wiki](https://img.shields.io/github/actions/workflow/status/Variably-Constant/Wgpu/wiki-deploy.yml?branch=main&label=wiki&style=flat-square)](https://variably-constant.github.io/Wgpu/)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](https://github.com/Variably-Constant/Wgpu/blob/main/LICENSE)
[![PowerShell](https://img.shields.io/badge/PowerShell-7.6%2B%20%7C%205.1-5391FE.svg?style=flat-square)](https://learn.microsoft.com/powershell/)

**[Wiki](https://variably-constant.github.io/Wgpu/)** | [Getting started](https://variably-constant.github.io/Wgpu/docs/tutorials/getting-started/) | [Reference](https://variably-constant.github.io/Wgpu/docs/reference/) | [Changelog](https://github.com/Variably-Constant/Wgpu/blob/main/CHANGELOG.md)

Run your own shaders on the GPU from PowerShell. Buffers, textures, shaders and pipelines are PowerShell objects, and compute shaders run over arrays, or over buffers that stay on the GPU, through Direct3D 12, Vulkan, Metal or OpenGL. [wgpu](https://wgpu.rs/) 30 is compiled into the module. It runs in PowerShell 7.6 or later and in Windows PowerShell 5.1, and is built with [PoWerRuSt](https://github.com/Variably-Constant/PWRS).

</div>

---

<details>
<summary><b>Table of contents</b></summary>

- [Features](#features)
- [Quick start](#quick-start)
- [Why](#why)
- [Cmdlets](#cmdlets)
- [Tested platforms](#tested-platforms)
- [Building from source](#building-from-source)
- [Repository layout](#repository-layout)
- [Wiki](#wiki)
- [Use of AI tools](#use-of-ai-tools)
- [License](#license)
- [Contributing](#contributing)

</details>

---

## Features

<details open>
<summary><b>What you get</b></summary>

- [Compute shaders](https://variably-constant.github.io/Wgpu/docs/how-to/how-to-run-a-compute-shader/) in WGSL, GLSL or SPIR-V, run over PowerShell arrays or over buffers that stay on the GPU.
- [Math over arrays](https://variably-constant.github.io/Wgpu/docs/how-to/how-to-map-and-reduce-arrays/) with no shader to write: an expression for each element, and sums, averages, minimums and maximums.
- [Offscreen rendering](https://variably-constant.github.io/Wgpu/docs/how-to/how-to-render-offscreen/) into textures and image files.
- [Textures](https://variably-constant.github.io/Wgpu/docs/how-to/how-to-work-with-textures-and-images/) in every format wgpu supports, loaded from and saved to sixteen image file formats.
- [Image files](https://variably-constant.github.io/Wgpu/docs/reference/images/#follow-a-files-orientation-and-color-profile) loaded with their orientation and color profile applied, HDR images included.
- [Photoshop documents, SVG files and PDF pages](https://variably-constant.github.io/Wgpu/docs/reference/images/#load-a-photoshop-document) loaded as textures.
- [Animations and multi-page files](https://variably-constant.github.io/Wgpu/docs/reference/images/#load-and-save-frames-and-pages) loaded and saved, one frame or page per texture layer.
- [Mip levels, BC compression and Basis Universal files](https://variably-constant.github.io/Wgpu/docs/reference/images/#compress-a-texture) made on the GPU.
- [Image editing on the GPU](https://variably-constant.github.io/Wgpu/docs/reference/images/): resizing, rotating, color changes, tone mapping, blurring, sharpening, edge detection, smoothing and clarity.
- [Normal maps](https://variably-constant.github.io/Wgpu/docs/reference/images/#make-normal-maps) from height maps, and [cube maps and lighting maps](https://variably-constant.github.io/Wgpu/docs/how-to/how-to-light-a-scene-with-an-environment/) for image-based lighting.
- [Texture comparison](https://variably-constant.github.io/Wgpu/docs/reference/images/#compare-and-measure-textures) against a reference, by MSE, PSNR and SSIM.
- [Shaders checked and translated](https://variably-constant.github.io/Wgpu/docs/how-to/how-to-check-and-translate-shaders/) from WGSL, GLSL or SPIR-V into WGSL, SPIR-V, GLSL, HLSL or MSL, with no GPU needed.
- [Any adapter](https://variably-constant.github.io/Wgpu/docs/how-to/how-to-choose-an-adapter/) chosen by name, and [commands recorded by hand](https://variably-constant.github.io/Wgpu/docs/how-to/how-to-record-commands-by-hand/).
- [Methods that return tasks](https://variably-constant.github.io/Wgpu/docs/how-to/how-to-wait-without-blocking/), and Ctrl+C stops any cmdlet that is waiting for the GPU.
- [An error id for every failure](https://variably-constant.github.io/Wgpu/docs/reference/error-reference/), and an exception type a script can catch.
- [A Rust library](https://variably-constant.github.io/Wgpu/docs/how-to/how-to-use-the-rust-library/) on crates.io, with the same code the cmdlets use.
- Nothing else to install: wgpu and its shader compilers are compiled into the module.

</details>

## Quick start

```powershell
Install-Module Wgpu -Scope CurrentUser
```

```powershell
PS> Invoke-WgpuMap 'x * x' ([float[]](1..5))
1
4
9
16
25

PS> Get-WgpuDevice | Select-Object Adapter, Backend, DeviceType
Adapter                 Backend  DeviceType
-------                 -------  ----------
NVIDIA GeForce RTX 5070  Vulkan DiscreteGpu

PS> Test-WgpuShader 'fn half(x: f32) -> f32 { let two: f32 = 2u; return x / two; }' -Diagnostics | Select-Object Line, Column, Message
Line Column Message
---- ------ -------
   1     30 the type of `two` is expected to be `f32`, but got `u32`
```

The first command squares five numbers on the GPU, the second shows the device it ran on, and the third checks a shader with no GPU at all. The wiki's [tutorials](https://variably-constant.github.io/Wgpu/docs/tutorials/) go on from here, a chapter at a time, to buffers, compute shaders, textures and drawing.

## Why

wgpu is the Rust implementation of WebGPU that Firefox's WebGPU uses. It gives one API, with validation, over Direct3D 12, Vulkan, Metal and OpenGL. This module compiles wgpu into a native library, which both PowerShell editions load through [PWRS](https://github.com/Variably-Constant/PWRS), and offers it as cmdlets and objects. A script can then run its own shaders on the GPU over the arrays it already has. The wiki page [Why Wgpu](https://variably-constant.github.io/Wgpu/docs/explanation/why-wgpu/) describes what the module adds and what it does not do, and [How Data Moves](https://variably-constant.github.io/Wgpu/docs/explanation/how-data-moves/) gives measured times for copying data to and from the GPU.

## Cmdlets

<details>
<summary><b>44 cmdlets</b></summary>

| Area | Cmdlets |
|---|---|
| Adapters and devices | [`Get-WgpuAdapter`](https://variably-constant.github.io/Wgpu/docs/reference/powershell/device-cmdlets/#get-wgpuadapter), [`Open-WgpuDevice`](https://variably-constant.github.io/Wgpu/docs/reference/powershell/device-cmdlets/#open-wgpudevice), [`Get-WgpuDevice`](https://variably-constant.github.io/Wgpu/docs/reference/powershell/device-cmdlets/#get-wgpudevice), [`Close-WgpuDevice`](https://variably-constant.github.io/Wgpu/docs/reference/powershell/device-cmdlets/#close-wgpudevice), [`Wait-WgpuDevice`](https://variably-constant.github.io/Wgpu/docs/reference/powershell/device-cmdlets/#wait-wgpudevice), [`Set-WgpuLog`](https://variably-constant.github.io/Wgpu/docs/reference/powershell/device-cmdlets/#set-wgpulog) |
| Buffers | [`New-WgpuBuffer`](https://variably-constant.github.io/Wgpu/docs/reference/powershell/buffer-cmdlets/#new-wgpubuffer), [`Read-WgpuBuffer`](https://variably-constant.github.io/Wgpu/docs/reference/powershell/buffer-cmdlets/#read-wgpubuffer), [`Write-WgpuBuffer`](https://variably-constant.github.io/Wgpu/docs/reference/powershell/buffer-cmdlets/#write-wgpubuffer), [`Copy-WgpuBuffer`](https://variably-constant.github.io/Wgpu/docs/reference/powershell/buffer-cmdlets/#copy-wgpubuffer), [`Clear-WgpuBuffer`](https://variably-constant.github.io/Wgpu/docs/reference/powershell/buffer-cmdlets/#clear-wgpubuffer), [`Remove-WgpuBuffer`](https://variably-constant.github.io/Wgpu/docs/reference/powershell/buffer-cmdlets/#remove-wgpubuffer) |
| Compute | [`Invoke-WgpuCompute`](https://variably-constant.github.io/Wgpu/docs/reference/powershell/compute-cmdlets/#invoke-wgpucompute), [`Invoke-WgpuMap`](https://variably-constant.github.io/Wgpu/docs/reference/powershell/compute-cmdlets/#invoke-wgpumap), [`Measure-WgpuArray`](https://variably-constant.github.io/Wgpu/docs/reference/powershell/compute-cmdlets/#measure-wgpuarray), [`New-WgpuComputePipeline`](https://variably-constant.github.io/Wgpu/docs/reference/powershell/compute-cmdlets/#new-wgpucomputepipeline), [`New-WgpuBindGroup`](https://variably-constant.github.io/Wgpu/docs/reference/powershell/compute-cmdlets/#new-wgpubindgroup) |
| Commands | [`New-WgpuCommandEncoder`](https://variably-constant.github.io/Wgpu/docs/reference/powershell/command-cmdlets/#new-wgpucommandencoder), [`Submit-WgpuCommand`](https://variably-constant.github.io/Wgpu/docs/reference/powershell/command-cmdlets/#submit-wgpucommand), [`New-WgpuQuerySet`](https://variably-constant.github.io/Wgpu/docs/reference/powershell/command-cmdlets/#new-wgpuqueryset) |
| Shaders | [`New-WgpuShader`](https://variably-constant.github.io/Wgpu/docs/reference/powershell/shader-cmdlets/#new-wgpushader), [`Test-WgpuShader`](https://variably-constant.github.io/Wgpu/docs/reference/powershell/shader-cmdlets/#test-wgpushader), [`Get-WgpuShaderInfo`](https://variably-constant.github.io/Wgpu/docs/reference/powershell/shader-cmdlets/#get-wgpushaderinfo), [`ConvertTo-WgpuShader`](https://variably-constant.github.io/Wgpu/docs/reference/powershell/shader-cmdlets/#convertto-wgpushader) |
| Textures and images | [`New-WgpuTexture`](https://variably-constant.github.io/Wgpu/docs/reference/powershell/texture-cmdlets/#new-wgputexture), [`Read-WgpuTexture`](https://variably-constant.github.io/Wgpu/docs/reference/powershell/texture-cmdlets/#read-wgputexture), [`Write-WgpuTexture`](https://variably-constant.github.io/Wgpu/docs/reference/powershell/texture-cmdlets/#write-wgputexture), [`Import-WgpuImage`](https://variably-constant.github.io/Wgpu/docs/reference/powershell/texture-cmdlets/#import-wgpuimage), [`Export-WgpuImage`](https://variably-constant.github.io/Wgpu/docs/reference/powershell/texture-cmdlets/#export-wgpuimage), [`Resize-WgpuTexture`](https://variably-constant.github.io/Wgpu/docs/reference/powershell/texture-cmdlets/#resize-wgputexture), [`Convert-WgpuTexture`](https://variably-constant.github.io/Wgpu/docs/reference/powershell/texture-cmdlets/#convert-wgputexture), [`ConvertTo-WgpuNormalMap`](https://variably-constant.github.io/Wgpu/docs/reference/powershell/texture-cmdlets/#convertto-wgpunormalmap), [`ConvertTo-WgpuCubeMap`](https://variably-constant.github.io/Wgpu/docs/reference/powershell/texture-cmdlets/#convertto-wgpucubemap), [`ConvertFrom-WgpuCubeMap`](https://variably-constant.github.io/Wgpu/docs/reference/powershell/texture-cmdlets/#convertfrom-wgpucubemap), [`ConvertTo-WgpuIrradianceMap`](https://variably-constant.github.io/Wgpu/docs/reference/powershell/texture-cmdlets/#convertto-wgpuirradiancemap), [`ConvertTo-WgpuSpecularMap`](https://variably-constant.github.io/Wgpu/docs/reference/powershell/texture-cmdlets/#convertto-wgpuspecularmap), [`New-WgpuBrdfTable`](https://variably-constant.github.io/Wgpu/docs/reference/powershell/texture-cmdlets/#new-wgpubrdftable), [`Join-WgpuTexture`](https://variably-constant.github.io/Wgpu/docs/reference/powershell/texture-cmdlets/#join-wgputexture), [`Compare-WgpuTexture`](https://variably-constant.github.io/Wgpu/docs/reference/powershell/texture-cmdlets/#compare-wgputexture), [`Measure-WgpuTexture`](https://variably-constant.github.io/Wgpu/docs/reference/powershell/texture-cmdlets/#measure-wgputexture), [`New-WgpuSampler`](https://variably-constant.github.io/Wgpu/docs/reference/powershell/texture-cmdlets/#new-wgpusampler), [`Get-WgpuTextureFormat`](https://variably-constant.github.io/Wgpu/docs/reference/powershell/texture-cmdlets/#get-wgputextureformat) |
| Rendering | [`New-WgpuRenderPipeline`](https://variably-constant.github.io/Wgpu/docs/reference/powershell/render-cmdlets/#new-wgpurenderpipeline), [`Invoke-WgpuRender`](https://variably-constant.github.io/Wgpu/docs/reference/powershell/render-cmdlets/#invoke-wgpurender) |

</details>

Each cmdlet's entry gives its syntax, every parameter with its type, what it takes from the pipeline and writes, and the errors it raises. The [reference's task pages](https://variably-constant.github.io/Wgpu/docs/reference/) show the cmdlets in use, with their output. The cmdlets write objects of [32 classes](https://variably-constant.github.io/Wgpu/docs/reference/powershell/types/#classes), which also have methods that scripts can call, and take values of [48 enumerations](https://variably-constant.github.io/Wgpu/docs/reference/powershell/types/#enumerations).

## Tested platforms

Each platform's library was built from this repository with Rust 1.99.0, PoWerRuSt 1.1.0 and cargo-pwrs 1.1.0, checked with clippy with every warning treated as an error, and tested:

| Platform | Machine and adapter | PowerShell | Unit tests | Pester tests |
|---|---|---|---|---|
| Windows x64 | Windows 11 on an NVIDIA GeForce RTX 5070; the unit tests also on Microsoft's software renderer, WARP | 7.7.0, 7.6.10, 5.1 | 352 passed | 380 passed |
| Windows Arm64 | GitHub's runner, on WARP | 7.6.10, 5.1 | 352 passed | 378 passed, 2 skipped |
| Linux x64 | Ubuntu virtual machine with no GPU, on a software adapter | 7.7.0, 7.6.10 | 350 passed | 378 passed, 2 skipped |
| Linux Arm64 | GitHub's runner, on Mesa's llvmpipe | 7.6.10 | 350 passed | 378 passed, 2 skipped |
| macOS on Apple silicon | GitHub's runner, on Apple's paravirtual GPU through Metal | 7.6.10 | 350 passed | 372 passed, 8 skipped |
| macOS on Intel | GitHub's runner, on Apple's paravirtual GPU through Metal | 7.6.4 | 350 passed | 373 passed, 7 skipped |

Each test skipped in these runs needs a feature that adapter lacks, and the test output gives that reason. Every example in the wiki ran on Windows x64 in PowerShell 7.7.0 and printed the output its page shows. In Windows PowerShell 5.1 every example ran without errors other than those its page shows. The wiki's [Where It Has Been Run](https://variably-constant.github.io/Wgpu/docs/reference/where-it-has-been-run/) lists every version used in each run, and what has not been run.

## Building from source

The module builds from this repository with Rust 1.99.0 (named in `rust-toolchain.toml`, so rustup installs it), [PoWerRuSt](https://crates.io/crates/PoWerRuSt) 1.1.0 from crates.io, and cargo-pwrs 1.1.0, the build tool of the same release. On Windows x64 the build needs the Visual Studio 2022 Build Tools with their ATL component, which DXC uses. Every x64 build needs [nasm](https://www.nasm.us/) on `PATH`, for the AVIF decoder's assembly code:

```text
cargo install cargo-pwrs --version 1.1.0 --locked
cargo pwrs build --release
cargo clippy -p wgpu-pwsh --no-deps --all-targets -- -D warnings
cargo pwrs test --release
```

The build writes the module folder to `target\pwrs\Wgpu`. In the wiki, [Building From Source](https://variably-constant.github.io/Wgpu/docs/building/building-from-source/) lists what each platform's build needs and what is in the folder, [How To Run The Tests](https://variably-constant.github.io/Wgpu/docs/building/how-to-run-the-tests/) describes what each kind of test checks, and [How To Update The Docs](https://variably-constant.github.io/Wgpu/docs/building/how-to-update-the-docs/) shows how the wiki's reference and example output are generated.

## Repository layout

| Path | Role |
|---|---|
| `src/lib.rs` | the module's exports, and the Rust library's |
| `src/device.rs`, `src/names.rs` | instances, adapters and devices; features, limits and backends |
| `src/buffer.rs`, `src/element.rs` | buffers, and the conversions between PowerShell's arrays and their elements |
| `src/shader.rs` | parsing, validating, reflecting and translating shaders with naga, with no device |
| `src/compute.rs`, `src/pipeline.rs`, `src/binding.rs` | compute runs, expressions and reductions; pipelines; resources bound to a shader |
| `src/encoder.rs`, `src/render.rs` | command encoders, passes, command buffers and query sets; render pipelines and offscreen drawing |
| `src/texture.rs` | textures, views, samplers and the format list |
| `src/image_io.rs`, `src/texfile.rs`, `src/convert.rs`, `src/texel.rs` | image, DDS and KTX2 files; mip levels and format conversions on the GPU; BC encoding; texels packed on the CPU |
| `src/transform.rs`, `src/color.rs`, `src/alpha.rs`, `src/normal.rs` | a texture's size and orientation; its channels and colors, and channels of several textures packed into one; alpha for cutouts; normal maps |
| `src/filter.rs`, `src/filter_reference.rs`, `tools/filter_reference.py` | blurs, unsharp masks and edges; the numbers their tests check against, which the Python script computes with scipy and scikit-image |
| `src/compare.rs` | textures compared with a reference, and measured |
| `src/cube.rs`, `src/cube_reference.rs`, `tools/cube_reference.py` | cube maps and the lighting maps; the numbers their tests check against, which the Python script computes in doubles |
| `src/astc.rs`, `src/basis.rs`, `build.rs`, `native/` | the ASTC decoder; Basis Universal's encoder and transcoder, built by `build.rs`, with the C file that captures the text Basis Universal prints |
| `vendor/` | Basis Universal 2.50 as its release ships it, block_compression 0.11.0's shaders with the changes `vendor/block_compression/CHANGES.md` describes, and wgpu-core 30.0.2 with the changes `vendor/wgpu-core/CHANGES.md` describes |
| `src/tasks.rs`, `src/error.rs` | methods that return tasks; the error records the module raises |
| `src/gpu.rs` | the Rust library, with its unit tests |
| `src/faults.rs` | the report the unit tests write on Windows of a fault that ends their process |
| `tests/*.Tests.ps1` | the Pester suites `cargo pwrs test` runs in both hosts |
| `tests/version_references.rs` | the check that the crates.io README, the Rust library's page and the CHANGELOG name the crate's version |
| `examples/library.rs` | the Rust library used with no PowerShell |
| `tools/` | the generator of the wiki's reference and the error lists it reads, the runner that writes every example's output, the wiki's images and shader slots, and its link, highlighting and wording checks |
| `wiki/` | the Hugo site the wiki is published as, on the Hextra theme |
| `licenses/` | license texts for crates whose packages do not include one, and for compiled-in code whose own files do not include its license; the license notices quote them |
| `rust-toolchain.toml`, `.cargo/config.toml` | the Rust release every build uses; the baseline CPUs and the static C runtime |
| `Cargo.toml`, `Cargo.lock` | the crate, `wgpu-pwsh`, and the exact versions of its dependencies every build compiles |
| `README.crates.md` | the README crates.io shows for the crate |
| `CHANGELOG.md` | what changed in each version |
| `LICENSE` | MIT |

## Wiki

The documentation is published at [variably-constant.github.io/Wgpu](https://variably-constant.github.io/Wgpu/), built from [`wiki/content`](https://github.com/Variably-Constant/Wgpu/tree/main/wiki/content) and organized by the Diataxis framework. It has:

- a tutorial in seven chapters;
- twenty-one how-to guides;
- four explanations;
- a reference: nine pages by task, every cmdlet's syntax and parameters, every class and enumeration, and every error id;
- the record of where the module has been run;
- three pages on building, testing and updating the docs.

Every example in the wiki was run, and `tools/Invoke-Documentation.ps1` wrote the output it printed into the page.

## Use of AI tools

The author used Claude (Anthropic) via the Claude Code CLI for code development assistance, documentation drafting and test scripting during the preparation of this repository. All design decisions and the final content were determined by the author. The Rust implementation, the unit tests and the Pester suites were verified through zero-warning `cargo clippy` passes, `cargo pwrs test` in PowerShell 7 and Windows PowerShell 5.1, and the wiki's examples, run against the built module on Windows 11 x64.

## License

MIT, in [LICENSE](https://github.com/Variably-Constant/Wgpu/blob/main/LICENSE). The module includes code under these licenses:

- wgpu and naga, MIT or Apache-2.0, and the image crate, MIT or Apache-2.0, with their dependencies;
- Basis Universal, Apache-2.0, with the zstd, tinyexr, qoi, tinydds and Android ASTC decoder code it includes, under the BSD-3-Clause, MIT and Apache-2.0 licenses;
- block_compression's shaders, MIT.

cargo-pwrs writes the license notices into the module folder. `THIRD-PARTY-NOTICES.txt` at the root covers the assemblies PWRS compiles and the four .NET assemblies shipped for Windows PowerShell. Another `THIRD-PARTY-NOTICES.txt` beside each platform's native library gives the license of each crate compiled into that library.

## Contributing

Issues and pull requests go to [github.com/Variably-Constant/Wgpu](https://github.com/Variably-Constant/Wgpu). A change keeps clippy clean with warnings denied, with and without the module feature, and `cargo pwrs test --release` passing in both hosts, and an example added to the wiki shows the output `tools/Invoke-Documentation.ps1` wrote for it.
