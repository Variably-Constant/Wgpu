---
title: Where It Has Been Run
weight: 120
---

What has been built and run, on what, and what it showed. The table is the Windows 11 machine every example on these pages ran on: each row is a run of the release module `cargo pwrs build --release` wrote from the repository's committed files, imported from its folder. [Linux](#linux) is a run of the suites on a virtual machine, [GitHub's runners](#githubs-runners) build and test the four platforms no owned machine covers, and the list at the end names what has not been run.

| | |
|---|---|
| Machine | AMD Ryzen 9 7900X, Windows 11 Pro 10.0.26200, with the Visual Studio 2022 Build Tools 17.14 and their ATL component |
| GPUs | NVIDIA GeForce RTX 5070, driver 32.0.16.2140 (621.40), and the processor's AMD Radeon Graphics, driver 32.0.21042.62; and WARP, the Microsoft Basic Render Driver 10.0.26100.9818 |
| Adapters | Get-WgpuAdapter lists each GPU through Vulkan and through Direct3D 12, and WARP through Direct3D 12; the default device is the RTX 5070 through Vulkan |
| Hosts | PowerShell 7.7.0 on .NET 11.0.0 and Windows PowerShell 5.1.26100.9818 on .NET Framework 4.8.9363, both with Pester 6.2.0; for the Pester suites, also PowerShell 7.6.10 on .NET 10.0.15 |
| Built with | Rust 1.99.0, cargo-pwrs 1.1.0 and PoWerRuSt 1.1.0 from crates.io, wgpu and naga 30.0.2, wgpu-core 30.0.2 with the changes `vendor/wgpu-core/CHANGES.md` describes, DXC from mach-dxcompiler 2026.10.26 (141dd7f), the image crate 0.25.10, rav1d 1.1.0 through avif-decode 3.0.0, its x86-64 assembly built with nasm 2.16.01, and Basis Universal 2.50 from `vendor/basis_universal` through the Build Tools' MSVC 14.44.35207; `.cargo/config.toml`'s x86-64 baseline and static C runtime, and no `RUSTFLAGS`; the released library has the path of cargo's home folder replaced by `/cargo`, as [Building From Source](Building-From-Source.md#build-the-module) shows |
| Result | clippy and rustdoc with warnings denied, with and without the module feature, both clean; the 352 Rust unit tests passed, and the 380 Pester tests passed in PowerShell 7.7.0 and 7.6.10 and in Windows PowerShell 5.1, with the surface check finding every cmdlet run, every pipeline parameter fed and every ShouldProcess asked |
| On WARP | the 352 Rust unit tests passed with `WGPU_PWSH_TEST_ADAPTER` set to `Basic Render`, as [How To Run The Tests](How-To-Run-The-Tests.md#run-them-on-another-adapter) shows; the Pester suites were not run with WARP as the default device |
| Repeated | the Rust unit tests 40 times in a row with none failing, at the commit that brought in the module's handling of the three faults of NVIDIA's driver [Devices And Instances](Devices-And-Instances.md#nvidias-driver-on-windows) describes |
| Rust library | `examples/library.rs`, built without the module feature, ran on the RTX 5070 through Vulkan and printed what [How To Use The Rust Library](How-To-Use-The-Rust-Library.md) shows |
| Examples | the 2081 examples of the README and of 41 pages of this wiki, each page's in order in a process of its own, in PowerShell 7.7.0: every one printed the output its page shows. In Windows PowerShell 5.1 every one ran but those marked for PowerShell 7, and none ended in an error its page does not show. Most ran on the RTX 5070, the default device; others opened devices on the Radeon and on WARP and gave them buffers, and ran shaders on WARP |
| Dependents | `dumpbin /dependents` on the native library lists only DLLs that are part of Windows |
| Timed | the copies and runs [How Data Moves](How-Data-Moves.md#what-that-costs) measures, nine rounds after one to warm up, each step after a full garbage collection, in eight processes of PowerShell 7.7.0 and eight of Windows PowerShell 5.1 taking turns |

## Linux

An Ubuntu virtual machine with no GPU, on Linux 6.8.0-151, running the code these pages describe, built there for glibc 2.35 through zig 0.16.0 and cargo-zigbuild 0.23.4 built at the commit [Building From Source](Building-From-Source.md#install-what-the-build-needs) names, with Rust 1.99.0 and cargo-pwrs 1.1.0, and rav1d's x86-64 assembly built with nasm 2.16.01.

| | |
|---|---|
| Hosts | PowerShell 7.6.10 on .NET 10.0.15 and 7.7.0 on .NET 11.0.0, both with Pester 6.2.0 |
| Result | clippy with warnings denied, with and without the module feature, clean, with gcc 13.3.0 compiling Basis Universal; the 350 Rust unit tests passed; the newest glibc symbol the library asks for is 2.35; and the Pester suites passed on the machine's software adapter in both PowerShells, 378 tests with 2 skipped, each skip saying why, with the surface check finding every cmdlet run, every pipeline parameter fed and every ShouldProcess asked. The module's build printed no warning |

## GitHub's runners

The workflow `.github/workflows/ci.yml` builds and tests the four platforms no owned machine covers, on GitHub's hosted runners, none of which has a GPU of its own. Each job lints the crate with and without the module feature, runs `cargo pwrs test --release`, and lists the adapters. Its last run was of the code these pages describe, with Rust 1.99.0, cargo-pwrs 1.1.0 and Pester 6.2.0, and on each platform the notices beside the library quote a license text for every crate it links. Every skipped test says why it was skipped.

| Platform | Runner | What ran |
|---|---|---|
| macOS on Apple silicon | `macos-latest`, macOS 26, PowerShell 7.6.10 | clippy clean both ways; the 350 Rust unit tests passed; 372 Pester tests passed and 8 skipped, on the Apple Paravirtual device through Metal; the surface check found every cmdlet run, every pipeline parameter fed and every ShouldProcess asked |
| macOS on Intel | `macos-15-intel`, macOS 15, PowerShell 7.6.4 | the 350 unit tests passed, and 373 Pester tests passed and 7 skipped, on the Apple Paravirtual device through Metal, which lists itself there as a discrete GPU; rav1d's x86-64 assembly was built with Homebrew's nasm 3.02 |
| Windows on Arm64 | `windows-11-arm`, PowerShell 7.6.10 and Windows PowerShell 5.1.26100.9974 | clippy clean both ways; the 352 Rust unit tests passed on WARP, the runner's only adapter, and 378 Pester tests passed and 2 skipped in both hosts, with Direct3D 12 compiling every shader with the `dxcompiler.dll` the module ships there; the surface check found every cmdlet run, every pipeline parameter fed and every ShouldProcess asked |
| Linux on Arm64 | `ubuntu-24.04-arm`, glibc 2.35 through cargo-zigbuild and zig 0.16.0, PowerShell 7.6.10 | clippy clean both ways; the 350 Rust unit tests passed, and 378 Pester tests passed and 2 skipped on Mesa's software Vulkan, which lists as llvmpipe (LLVM 20.1.2); the newest glibc symbol the library asks for is 2.35 |

## Not run

- Other GPUs and drivers: Intel's, AMD's discrete GPUs, and NVIDIA drivers other than 621.40.
- Other Windows versions, and Windows Server.
