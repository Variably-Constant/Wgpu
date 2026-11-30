# Times where the work of one compute run goes, for the wiki's How Data
# Moves: 2^23 floats (32 MiB, 32768 workgroups of 256) doubled in place,
# bound as an array, which is uploaded and read back, and as a buffer
# already on the GPU; an upload and a read on their own, by cmdlet and by
# method; a read into one array made before the rounds, by -Destination and
# by ReadInto; and a read's array assigned straight and through a script
# block.
# Nine rounds of each after one to warm up; prints the median and the
# range of each, in milliseconds. -Isolate runs a blocking, compacting
# collection of every generation before each case, so no case runs while
# the collector still works through the garbage of the one before it,
# and prints the collections each case's rounds made. The two cases whose
# array PowerShell unrolls into boxed elements run last: for about twenty
# reads after them, the GPU's copy of 32 MiB into a staging buffer takes
# about 6.5 ms where it otherwise takes 1.7.
#
#   pwsh -NoProfile -File tools/Measure-DataMoves.ps1 -Isolate
param(
    [string]$Module = (Join-Path $PSScriptRoot '..\target\pwrs\Wgpu\Wgpu.psd1'),
    [int]$Rounds = 9,
    [switch]$Isolate
)
Import-Module (Resolve-Path $Module).Path -ErrorAction Stop
"edition $($PSVersionTable.PSEdition) $($PSVersionTable.PSVersion); device $((Get-WgpuDevice).Adapter) $((Get-WgpuDevice).Backend)"
$double = @'
@group(0) @binding(0) var<storage, read_write> v: array<f32>;
@compute @workgroup_size(256)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    if (id.x < arrayLength(&v)) { v[id.x] = v[id.x] * 2.0; }
}
'@
$count = 1 -shl 23
$array = [float[]]::new($count)
for ($i = 0; $i -lt $count; $i++) { $array[$i] = $i % 1000 }
$pipeline = New-WgpuComputePipeline $double
$buffer = New-WgpuBuffer $array

function Measure-Case([string]$Name, [scriptblock]$Run) {
    if ($Isolate) {
        [GC]::Collect(2, [GCCollectionMode]::Forced, $true, $true)
        [GC]::WaitForPendingFinalizers()
    }
    $null = & $Run
    $before = 0..2 | ForEach-Object { [GC]::CollectionCount($_) }
    $cpu = [System.Collections.Generic.List[double]]::new()
    $gpu = [System.Collections.Generic.List[double]]::new()
    for ($r = 0; $r -lt $Rounds; $r++) {
        $clock = [Diagnostics.Stopwatch]::StartNew()
        $result = & $Run
        $cpu.Add($clock.Elapsed.TotalMilliseconds)
        if ($result -and $result.PSObject.Properties['GpuTimeNs'] -and $null -ne $result.GpuTimeNs) { $gpu.Add($result.GpuTimeNs / 1e6) }
    }
    $line = '{0,-28} wall median {1,8:N1} ms (range {2:N1}..{3:N1})' -f $Name, ($cpu | Sort-Object)[[int][math]::Floor($cpu.Count / 2)], ($cpu | Measure-Object -Minimum).Minimum, ($cpu | Measure-Object -Maximum).Maximum
    if ($gpu.Count) { $line += ('; GPU median {0:N2} ms (range {1:N2}..{2:N2})' -f ($gpu | Sort-Object)[[int][math]::Floor($gpu.Count / 2)], ($gpu | Measure-Object -Minimum).Minimum, ($gpu | Measure-Object -Maximum).Maximum) }
    if ($Isolate) {
        $after = 0..2 | ForEach-Object { [GC]::CollectionCount($_) }
        $line += ('; collections gen0 {0}, gen1 {1}, gen2 {2}' -f ($after[0] - $before[0]), ($after[1] - $before[1]), ($after[2] - $before[2]))
    }
    $line
}

Measure-Case 'array: upload, run, read' { Invoke-WgpuCompute $pipeline $array -PassThru }
Measure-Case 'buffer: run only' { Invoke-WgpuCompute $pipeline $buffer -PassThru }
Measure-Case 'upload: New-WgpuBuffer' { New-WgpuBuffer $array }
Measure-Case 'read: Read-WgpuBuffer' { Read-WgpuBuffer $buffer }
$kept = [float[]]::new($count)
Measure-Case 'read: -Destination' { Read-WgpuBuffer $buffer -Destination $kept }
Measure-Case 'read: ReadInto() method' { $buffer.ReadInto($kept) }
# The same 32 MiB copied between two .NET arrays, neither of them new: how
# fast this process copies memory, with no GPU and no mapping.
$copied = [float[]]::new($count)
Measure-Case 'copy: Array.Copy, kept arrays' { [Array]::Copy($array, $copied, $count) }
Measure-Case 'upload: Upload() method' { (Get-WgpuDevice).Upload($array, $null) }
# The array a method returns, assigned straight, through a script block,
# and through a script block with a comma in front.
Measure-Case 'assign: $x = Read()' { $x = $buffer.Read($null) }
Measure-Case 'assign: & { , Read() }' { $x = & { , $buffer.Read($null) } }
Measure-Case 'read: Read() method' { $buffer.Read($null) }
Measure-Case 'assign: & { Read() }' { $x = & { $buffer.Read($null) } }
"types: $(($buffer.Read($null)).GetType().Name), $((& { $buffer.Read($null) }).GetType().Name), $((& { , $buffer.Read($null) }).GetType().Name)"
