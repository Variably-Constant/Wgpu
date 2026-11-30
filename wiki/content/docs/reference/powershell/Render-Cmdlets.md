---
title: Rendering
weight: 60
---

The syntax, the parameters and the errors of `Invoke-WgpuRender` and `New-WgpuRenderPipeline`. The examples are on [Rendering](Rendering.md).

### Invoke-WgpuRender

Draws offscreen with a vertex and a fragment shader into a texture, or into an image file.

The shader is WGSL text or a Wgpu.Shader holding a vertex and a fragment entry point, or a pipeline from New-WgpuRenderPipeline; GLSL holds one stage, so it cannot draw. Each `@location` input of the vertex shader reads an array or buffer of its own from -Vertex, by name or in location order; a shader with no inputs draws -VertexCount vertices from vertex_index alone. -Binding gives the resources both stages use.

Alias: `Invoke-GpuRender`

```powershell
Invoke-WgpuRender [-Shader] <Object> [[-Width] <uint>] [[-Height] <uint>] [-Target <Texture>] [-Format <string>] [-Vertex <Object>] [-VertexCount <uint>] [-InstanceCount <uint>] [-Index <Object>] [-Binding <Object>] [-ClearColor <double[]>] [-Topology <PrimitiveTopology>] [-CullMode <CullMode>] [-Blend <BlendMode>] [-BlendSource <BlendFactor>] [-BlendDestination <BlendFactor>] [-BlendOperation <BlendOperation>] [-AlphaBlendSource <BlendFactor>] [-AlphaBlendDestination <BlendFactor>] [-AlphaBlendOperation <BlendOperation>] [-BlendConstant <double[]>] [-Depth] [-DepthFormat <string>] [-DepthCompare <CompareFunction>] [-DepthWrite] [-DepthBias <int>] [-DepthBiasSlopeScale <double>] [-DepthBiasClamp <double>] [-StencilCompare <CompareFunction>] [-StencilFail <StencilOperation>] [-StencilDepthFail <StencilOperation>] [-StencilPass <StencilOperation>] [-StencilReadMask <uint>] [-StencilWriteMask <uint>] [-BackStencilCompare <CompareFunction>] [-BackStencilFail <StencilOperation>] [-BackStencilDepthFail <StencilOperation>] [-BackStencilPass <StencilOperation>] [-StencilReference <uint>] [-ClearDepth <double>] [-ClearStencil <uint>] [-SampleCount <uint>] [-VertexEntry <string>] [-FragmentEntry <string>] [-Constant <IDictionary>] [-OutFile <string>] [-PassThru] [-Device <Device>] [<CommonParameters>]
```

| Parameter | Type | Pipeline | Description |
|---|---|---|---|
| `-AlphaBlendDestination` | [Wgpu.BlendFactor](Types.md#wgpublendfactor) |  | With -Blend Custom, what the alpha under the fragment is multiplied by; -BlendDestination when omitted. Default: -BlendDestination. |
| `-AlphaBlendOperation` | [Wgpu.BlendOperation](Types.md#wgpublendoperation) |  | With -Blend Custom, how the two alpha products combine; -BlendOperation when omitted. Default: -BlendOperation. |
| `-AlphaBlendSource` | [Wgpu.BlendFactor](Types.md#wgpublendfactor) |  | With -Blend Custom, what the fragment's alpha is multiplied by; -BlendSource when omitted. Default: -BlendSource. |
| `-BackStencilCompare` | [Wgpu.CompareFunction](Types.md#wgpucomparefunction) |  | -StencilCompare for triangles facing away; -StencilCompare's when omitted. Default: -StencilCompare's. |
| `-BackStencilDepthFail` | [Wgpu.StencilOperation](Types.md#wgpustenciloperation) |  | -StencilDepthFail for triangles facing away; -StencilDepthFail's when omitted. Default: -StencilDepthFail's. |
| `-BackStencilFail` | [Wgpu.StencilOperation](Types.md#wgpustenciloperation) |  | -StencilFail for triangles facing away; -StencilFail's when omitted. Default: -StencilFail's. |
| `-BackStencilPass` | [Wgpu.StencilOperation](Types.md#wgpustenciloperation) |  | -StencilPass for triangles facing away; -StencilPass's when omitted. Default: -StencilPass's. |
| `-Binding` | object |  | The resources for the shaders' bindings. |
| `-Blend` | [Wgpu.BlendMode](Types.md#wgpublendmode) |  | How fragments combine with the target; Replace when omitted. Constant mixes by -BlendConstant, and Custom takes -BlendSource, -BlendDestination and -BlendOperation. Default: Replace. |
| `-BlendConstant` | double[] |  | The color a blend factor of Constant reads, as red, green, blue and alpha; zero when omitted. Default: zero. |
| `-BlendDestination` | [Wgpu.BlendFactor](Types.md#wgpublendfactor) |  | With -Blend Custom, what the color under the fragment is multiplied by; Zero when omitted. Default: Zero. |
| `-BlendOperation` | [Wgpu.BlendOperation](Types.md#wgpublendoperation) |  | With -Blend Custom, how the two products combine; Add when omitted. Default: Add. |
| `-BlendSource` | [Wgpu.BlendFactor](Types.md#wgpublendfactor) |  | With -Blend Custom, what the fragment's color is multiplied by; One when omitted. Default: One. |
| `-ClearColor` | double[] |  | The color the target is cleared to, as red, green, blue and alpha; opaque black when omitted. Default: opaque black. |
| `-ClearDepth` | double |  | The depth the depth target starts at, from 0 to 1; 1 when omitted. Default: 1. |
| `-ClearStencil` | uint |  | The value the stencil starts at; 0 when omitted. Default: 0. |
| `-Constant` | IDictionary |  | Override constant values, by name or `@id`. |
| `-CullMode` | [Wgpu.CullMode](Types.md#wgpucullmode) |  | Which faces to discard; none when omitted. Default: none. |
| `-Depth` | switch |  | Test and write depth in a Depth32Float target; a pipeline from New-WgpuRenderPipeline draws as it was built. |
| `-DepthBias` | int |  | A constant added to each triangle's depth, in the depth format's smallest steps; 0 when omitted. Default: 0. |
| `-DepthBiasClamp` | double |  | The largest bias the two give together, or the most negative when below 0; no limit when omitted. Default: no limit. |
| `-DepthBiasSlopeScale` | double |  | A bias this many times the triangle's depth slope; 0 when omitted. Default: 0. |
| `-DepthCompare` | [Wgpu.CompareFunction](Types.md#wgpucomparefunction) |  | How a fragment's depth compares with the depth under it, for the fragment to be drawn; Less when omitted. Default: Less. |
| `-DepthFormat` | string |  | Test depth, stencil or both in a target of this format: Stencil8, Depth16Unorm, Depth24Plus, Depth24PlusStencil8, Depth32Float or Depth32FloatStencil8. |
| `-DepthWrite` | switch |  | Whether a fragment that passes the depth test writes its depth; true when omitted. Default: true. |
| `-Device` | [Wgpu.Device](Types.md#wgpudevice) |  | The device to draw on; the default device when omitted. Default: the default device. |
| `-Format` | string |  | The format of a new target texture; Rgba8Unorm when omitted. Default: Rgba8Unorm. |
| `-FragmentEntry` | string |  | The fragment entry point; the shader's only one when omitted. Default: the shader's only one. |
| `-Height` | uint |  | The height of the texture drawn into, when -Target is not given. |
| `-Index` | object |  | Indices to draw by: uint[] or ushort[], or a Wgpu.Buffer of either. |
| `-InstanceCount` | uint |  | Instances to draw; 1 when omitted. Default: 1. |
| `-OutFile` | string |  | Save the result as an image file. |
| `-PassThru` | switch |  | Write the texture even when -OutFile is given. |
| `-SampleCount` | uint |  | Samples per pixel, resolved into the target; 1 when omitted. A pipeline from New-WgpuRenderPipeline draws with its own. Default: 1. |
| `-Shader` | object |  | WGSL text or a Wgpu.Shader with a vertex and a fragment entry point, or a Wgpu.RenderPipeline. |
| `-StencilCompare` | [Wgpu.CompareFunction](Types.md#wgpucomparefunction) |  | How the stencil test compares -StencilReference with the stencil value under a fragment, the reference on the left; Always when omitted. Default: Always. |
| `-StencilDepthFail` | [Wgpu.StencilOperation](Types.md#wgpustenciloperation) |  | What a passed stencil test whose depth test fails does to the stencil value; Keep when omitted. Default: Keep. |
| `-StencilFail` | [Wgpu.StencilOperation](Types.md#wgpustenciloperation) |  | What a failed stencil test does to the stencil value; Keep when omitted. Default: Keep. |
| `-StencilPass` | [Wgpu.StencilOperation](Types.md#wgpustenciloperation) |  | What passing the stencil test and the depth test does to the stencil value; Keep when omitted. Default: Keep. |
| `-StencilReadMask` | uint |  | The bits of the reference and of the stencil value the stencil test compares; all of them when omitted. Default: all of them. |
| `-StencilReference` | uint |  | The value the stencil test compares with and Replace writes; 0 when omitted. A pipeline with no stencil test refuses it. Default: 0. |
| `-StencilWriteMask` | uint |  | The bits of the stencil value the stencil operations change; all of them when omitted. Default: all of them. |
| `-Target` | [Wgpu.Texture](Types.md#wgputexture) |  | A texture to draw into instead of a new one. |
| `-Topology` | [Wgpu.PrimitiveTopology](Types.md#wgpuprimitivetopology) |  | How vertices make primitives; TriangleList when omitted. Default: TriangleList. |
| `-Vertex` | object |  | The vertex inputs: a hashtable by input name, or arrays or buffers in location order. |
| `-VertexCount` | uint |  | Vertices to draw; from the first vertex input when omitted. Default: from the first vertex input. |
| `-VertexEntry` | string |  | The vertex entry point; the shader's only one when omitted. Default: the shader's only one. |
| `-Width` | uint |  | The width of the texture drawn into, when -Target is not given. |

Writes [Wgpu.Texture](Types.md#wgputexture).

#### Errors

The target: `WgpuNoShader`, `WgpuNoTarget`, `WgpuUnknownFormat` and `WgpuTexture`. The shader: `WgpuShaderInvalid`, `WgpuNoEntryPoint`, `WgpuEntryPointAmbiguous`, `WgpuVertexInput`, `WgpuLayout`, `WgpuShader` and `WgpuRenderPipeline`. The pipeline's tests and blend: `WgpuDepthFormat`, `WgpuTextureFormat`, `WgpuDepthTest`, `WgpuStencil`, `WgpuDepthBias` and `WgpuBlend`. The inputs: `WgpuNoVertices`, `WgpuVertexCount`, `WgpuNoData`, `WgpuNotNumeric`, `WgpuOutOfRange`, `WgpuBuffer`, `WgpuClearColor`, `WgpuClearDepth`, `WgpuClearStencil`, `WgpuBlendConstant`, `WgpuStencilReference`, and from `-Binding` the errors [Invoke-WgpuCompute](Compute-Cmdlets.md#invoke-wgpucompute) lists for resources. The draw: `WgpuDraw`, `WgpuSubmit`, `WgpuSubmitThread`, `WgpuPoll` and `WgpuStopped`. `-OutFile`: `WgpuImage`, `WgpuImageExtension`, `WgpuImageFormat`, `WgpuImageShape`, `WgpuImageWrite`, `WgpuTextureRead`, `WgpuRead` and `WgpuMap`. Without `-Device`, opening the default device: `WgpuLoader`, `WgpuNoAdapter` and `WgpuDevice`. Each is described in the [Error Reference](Error-Reference.md).

### New-WgpuRenderPipeline

Builds a render pipeline from a shader with a vertex and a fragment entry point, for one device and one target format.

Alias: `New-GpuRenderPipeline`

```powershell
New-WgpuRenderPipeline [-Shader] <Object> [-Format <string[]>] [-Depth] [-DepthFormat <string>] [-DepthCompare <CompareFunction>] [-DepthWrite] [-DepthBias <int>] [-DepthBiasSlopeScale <double>] [-DepthBiasClamp <double>] [-StencilCompare <CompareFunction>] [-StencilFail <StencilOperation>] [-StencilDepthFail <StencilOperation>] [-StencilPass <StencilOperation>] [-StencilReadMask <uint>] [-StencilWriteMask <uint>] [-BackStencilCompare <CompareFunction>] [-BackStencilFail <StencilOperation>] [-BackStencilDepthFail <StencilOperation>] [-BackStencilPass <StencilOperation>] [-Topology <PrimitiveTopology>] [-CullMode <CullMode>] [-Blend <BlendMode>] [-BlendSource <BlendFactor>] [-BlendDestination <BlendFactor>] [-BlendOperation <BlendOperation>] [-AlphaBlendSource <BlendFactor>] [-AlphaBlendDestination <BlendFactor>] [-AlphaBlendOperation <BlendOperation>] [-SampleCount <uint>] [-VertexEntry <string>] [-FragmentEntry <string>] [-Constant <IDictionary>] [-Label <string>] [-Device <Device>] [<CommonParameters>]
```

| Parameter | Type | Pipeline | Description |
|---|---|---|---|
| `-AlphaBlendDestination` | [Wgpu.BlendFactor](Types.md#wgpublendfactor) |  | With -Blend Custom, what the alpha under the fragment is multiplied by; -BlendDestination when omitted. Default: -BlendDestination. |
| `-AlphaBlendOperation` | [Wgpu.BlendOperation](Types.md#wgpublendoperation) |  | With -Blend Custom, how the two alpha products combine; -BlendOperation when omitted. Default: -BlendOperation. |
| `-AlphaBlendSource` | [Wgpu.BlendFactor](Types.md#wgpublendfactor) |  | With -Blend Custom, what the fragment's alpha is multiplied by; -BlendSource when omitted. Default: -BlendSource. |
| `-BackStencilCompare` | [Wgpu.CompareFunction](Types.md#wgpucomparefunction) |  | -StencilCompare for triangles facing away; -StencilCompare's when omitted. Default: -StencilCompare's. |
| `-BackStencilDepthFail` | [Wgpu.StencilOperation](Types.md#wgpustenciloperation) |  | -StencilDepthFail for triangles facing away; -StencilDepthFail's when omitted. Default: -StencilDepthFail's. |
| `-BackStencilFail` | [Wgpu.StencilOperation](Types.md#wgpustenciloperation) |  | -StencilFail for triangles facing away; -StencilFail's when omitted. Default: -StencilFail's. |
| `-BackStencilPass` | [Wgpu.StencilOperation](Types.md#wgpustenciloperation) |  | -StencilPass for triangles facing away; -StencilPass's when omitted. Default: -StencilPass's. |
| `-Blend` | [Wgpu.BlendMode](Types.md#wgpublendmode) |  | How fragments combine with the target; Replace when omitted. Constant mixes by the constant a draw sets, and Custom takes -BlendSource, -BlendDestination and -BlendOperation. Default: Replace. |
| `-BlendDestination` | [Wgpu.BlendFactor](Types.md#wgpublendfactor) |  | With -Blend Custom, what the color under the fragment is multiplied by; Zero when omitted. Default: Zero. |
| `-BlendOperation` | [Wgpu.BlendOperation](Types.md#wgpublendoperation) |  | With -Blend Custom, how the two products combine; Add when omitted. Default: Add. |
| `-BlendSource` | [Wgpu.BlendFactor](Types.md#wgpublendfactor) |  | With -Blend Custom, what the fragment's color is multiplied by; One when omitted. Default: One. |
| `-Constant` | IDictionary |  | Override constant values, by name or `@id`. |
| `-CullMode` | [Wgpu.CullMode](Types.md#wgpucullmode) |  | Which faces to discard; none when omitted. Default: none. |
| `-Depth` | switch |  | Test and write depth in a Depth32Float target. |
| `-DepthBias` | int |  | A constant added to each triangle's depth, in the depth format's smallest steps; 0 when omitted. Default: 0. |
| `-DepthBiasClamp` | double |  | The largest bias the two give together, or the most negative when below 0; no limit when omitted. Default: no limit. |
| `-DepthBiasSlopeScale` | double |  | A bias this many times the triangle's depth slope; 0 when omitted. Default: 0. |
| `-DepthCompare` | [Wgpu.CompareFunction](Types.md#wgpucomparefunction) |  | How a fragment's depth compares with the depth under it, for the fragment to be drawn; Less when omitted. Default: Less. |
| `-DepthFormat` | string |  | Test depth, stencil or both in a target of this format: Stencil8, Depth16Unorm, Depth24Plus, Depth24PlusStencil8, Depth32Float or Depth32FloatStencil8. |
| `-DepthWrite` | switch |  | Whether a fragment that passes the depth test writes its depth; true when omitted. Default: true. |
| `-Device` | [Wgpu.Device](Types.md#wgpudevice) |  | The device to build it on; the default device when omitted. Default: the default device. |
| `-Format` | string[] |  | The formats of the color targets; Rgba8Unorm when omitted. Default: Rgba8Unorm. |
| `-FragmentEntry` | string |  | The fragment entry point; the shader's only one when omitted. Default: the shader's only one. |
| `-Label` | string |  | The pipeline's label. |
| `-SampleCount` | uint |  | Samples per pixel; 1 when omitted. Default: 1. |
| `-Shader` | object | by value | WGSL text or a Wgpu.Shader with a vertex and a fragment entry point. |
| `-StencilCompare` | [Wgpu.CompareFunction](Types.md#wgpucomparefunction) |  | How the stencil test compares the stencil reference, which a pass sets, with the stencil value under a fragment, the reference on the left; Always when omitted. Default: Always. |
| `-StencilDepthFail` | [Wgpu.StencilOperation](Types.md#wgpustenciloperation) |  | What a passed stencil test whose depth test fails does to the stencil value; Keep when omitted. Default: Keep. |
| `-StencilFail` | [Wgpu.StencilOperation](Types.md#wgpustenciloperation) |  | What a failed stencil test does to the stencil value; Keep when omitted. Default: Keep. |
| `-StencilPass` | [Wgpu.StencilOperation](Types.md#wgpustenciloperation) |  | What passing the stencil test and the depth test does to the stencil value; Keep when omitted. Default: Keep. |
| `-StencilReadMask` | uint |  | The bits of the reference and of the stencil value the stencil test compares; all of them when omitted. Default: all of them. |
| `-StencilWriteMask` | uint |  | The bits of the stencil value the stencil operations change; all of them when omitted. Default: all of them. |
| `-Topology` | [Wgpu.PrimitiveTopology](Types.md#wgpuprimitivetopology) |  | How vertices make primitives; TriangleList when omitted. Default: TriangleList. |
| `-VertexEntry` | string |  | The vertex entry point; the shader's only one when omitted. Default: the shader's only one. |

Writes [Wgpu.RenderPipeline](Types.md#wgpurenderpipeline).

#### Errors

`WgpuNoShader`, `WgpuUnknownFormat`, `WgpuDepthFormat`, `WgpuTextureFormat`, `WgpuDepthTest`, `WgpuStencil`, `WgpuDepthBias`, `WgpuBlend`, `WgpuShaderInvalid`, `WgpuNoEntryPoint`, `WgpuEntryPointAmbiguous`, `WgpuVertexInput`, `WgpuLayout`, `WgpuShader` and `WgpuRenderPipeline`, and without `-Device`, opening the default device: `WgpuLoader`, `WgpuNoAdapter` and `WgpuDevice`. Each is described in the [Error Reference](Error-Reference.md), as is PWRS's `PwrsConversionError` for a `-Constant` value that is not a number.
