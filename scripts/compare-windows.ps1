# Run in PowerShell 7 from the repository root on an English Windows installation.
$ErrorActionPreference = 'Stop'
cargo build -q --release --locked -p sentinel-cli --example accuracy
if ($LASTEXITCODE) { throw "Build failed" }
$cpu = [System.Diagnostics.PerformanceCounter]::new('Processor','% Processor Time','_Total')
$memory = [System.Diagnostics.PerformanceCounter]::new('Memory','Available Bytes')
try {
    $samples = @(& .\target\release\examples\accuracy.exe | ForEach-Object {
        $cpuRef = $cpu.NextValue()
        $available = $memory.NextValue()
        $read = [DateTimeOffset]::UtcNow
        $sample = $_ | ConvertFrom-Json
        if ($sample.sequence -gt 1) {
            if ($sample.cpu.quality -ne 'ok' -or $sample.memory.quality -ne 'ok') { throw 'Invalid sample' }
            [pscustomobject]@{
                CPU = $sample.cpu.value
                Reference = $cpuRef
                MemoryErrorPct = 100 * [Math]::Abs($available - $sample.available.value) / $sample.total.value
                LagMs = ($read - [DateTimeOffset]$sample.observed_at).TotalMilliseconds
            }
        }
    })
    if ($LASTEXITCODE -or $samples.Count -ne 60) { throw 'Incomplete trace' }
    $average = ($samples | Measure-Object CPU -Average).Average
    $reference = ($samples | Measure-Object Reference -Average).Average
    $errorPct = ($samples | Measure-Object MemoryErrorPct -Maximum).Maximum
    $lag = ($samples | Measure-Object LagMs -Maximum).Maximum
    [pscustomobject]@{MeanCPU=$average; ReferenceCPU=$reference; MaxRAMErrorPct=$errorPct; MaxReadLagMs=$lag}
    if ([Math]::Abs($average - $reference) -gt 5 -or $errorPct -gt 2 -or $lag -gt 250) {
        throw 'Accuracy or synchronization check failed'
    }
} finally {
    $cpu.Dispose()
    $memory.Dispose()
}
