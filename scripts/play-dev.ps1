# Development & profiling launcher tuned for 16 GB RAM + 6C/12T CPU + RX 7600 XT 16 GB (ReVIctory Waves 1-4).
#   scripts\play-dev.ps1 [-GameDir <path>] [-Build diag|release] [-Console series-x|series-s]
#                        [-Output 720p|1080p|1440p|2k|4k|auto|<WxH>] [-RenderScale <0.5..1.0>]
#                        [-Fsr3 quality|balanced|performance] [-Fsr4K <profile>] [-FsrVersion 3|3.1|4] [-FrameGen]
#                        [-Panel] [-Borderless] [-Kbm] [-FpsCap 0|30|40|60]
#                        [-RayTracing] [-NoRayTracing] [-SoftPages] [-NoSoftPages] [-Stream] [-NoStream] [-Cbv]
#                        [-Quality default|perf|low] [-SkipBink]
#                        [-DebugLayer] [-DredLight] [-MemoryMap] [-Warm] [-WarmAll] [-Shaders] [-Safe]
#                        [-LogFile <path>] [-More @{...}]
# Note: -Console series-x and -RayTracing (VICTORY_BVH_BUILDER=1) follow play-dev defaults; pass -NoRayTracing to disable RT.
# Run from a normal (non-Administrator) PowerShell window so the GPU driver shader cache stays unified.
param(
    [string]$GameDir = $env:VICTORY_GAME_DIR,
    [ValidateSet('diag', 'release')][string]$Build = 'diag',
    [ValidateSet('series-s', 'series-x')][string]$Console = 'series-x',
    [string]$Output = '',
    [string]$RenderScale = '',
    [ValidateSet('', 'quality', 'balanced', 'performance')][string]$Fsr3 = '',
    [ValidateSet('', 'quality', 'balanced', 'performance')][string]$Fsr4K = '',
    [ValidateSet('3', '3.1', '4')][string]$FsrVersion = '3',
    [switch]$FrameGen,
    [switch]$Panel,
    [switch]$Borderless,
    [switch]$Kbm,
    [string]$FpsCap = '',
    [switch]$RayTracing,
    [switch]$NoRayTracing,
    [switch]$SoftPages,
    [switch]$NoSoftPages,
    [switch]$Stream,
    [switch]$NoStream,
    [switch]$Cbv,
    [ValidateSet('', 'default', 'perf', 'low')][string]$Quality = '',
    [switch]$SkipBink,
    [switch]$DebugLayer,
    [switch]$DredLight,
    [switch]$MemoryMap,
    [switch]$Warm,
    [switch]$WarmAll,
    [switch]$Shaders,
    [switch]$Safe,
    [string]$LogFile,
    [hashtable]$More = @{}
)

if ($WarmAll) { $Warm = $true }
if (-not $Safe) {
    if (-not $NoStream) { $Stream = $true }
    if (-not $NoSoftPages) { $SoftPages = $true }
}
if ($NoStream) { $Stream = $false }
if ($NoSoftPages) { $SoftPages = $false }
if (-not $LogFile) {
    $LogFile = Join-Path $env:LOCALAPPDATA "victory\dev-run-$Console-$Build.log"
}

$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$cfgFile = if ($env:VICTORY_CONFIG) { $env:VICTORY_CONFIG } else { Join-Path $repoRoot 'victory.toml' }
if (-not $GameDir -and (Test-Path $cfgFile)) {
    $m = Select-String -Path $cfgFile -Pattern "^\s*game_dir\s*=\s*['""]([^'""]+)['""]" | Select-Object -First 1
    if ($m) { $GameDir = $m.Matches[0].Groups[1].Value }
}

if (-not $Shaders -and -not $Warm) {
    if (-not $GameDir) {
        Write-Host "Set -GameDir or `$env:VICTORY_GAME_DIR to your game dump folder containing game_scarlett_master.exe."
        exit 2
    }
    $Exe = Join-Path $GameDir 'game_scarlett_master.exe'
    if (-not (Test-Path $Exe)) {
        Write-Host "No game_scarlett_master.exe found in $GameDir."
        exit 2
    }
}

$victory = Join-Path $repoRoot "target\$Build\victory.exe"
if (-not (Test-Path $victory)) {
    Write-Host "No $victory. Build it first:"
    if ($Build -eq 'diag') {
        Write-Host "  cargo build --locked --profile diag -p victory --features diagnostics"
    } else {
        Write-Host "  cargo build --release --locked -p victory"
    }
    exit 2
}

$preservedCache = $env:VICTORY_CACHE_DIR
$preservedData = $env:VICTORY_DATA_DIR
$preservedConfig = $env:VICTORY_CONFIG
$preservedFfx = $env:VICTORY_FIDELITYFX_DIR

Get-ChildItem Env:VICTORY_* | ForEach-Object { Remove-Item "Env:$($_.Name)" }

if ($preservedConfig) { $env:VICTORY_CONFIG = $preservedConfig }
if ($preservedData) { $env:VICTORY_DATA_DIR = $preservedData }
if ($GameDir) { $env:VICTORY_GAME_DIR = (Resolve-Path $GameDir).Path }
$env:VICTORY_CACHE_DIR = if ($preservedCache) { $preservedCache } else { Join-Path $env:LOCALAPPDATA 'VIctory\cache-pareto' }

$bundledFfx = Join-Path $repoRoot 'bin\fidelityfx-2.4.0'
if ($preservedFfx) {
    $env:VICTORY_FIDELITYFX_DIR = $preservedFfx
} elseif (Test-Path $bundledFfx) {
    $env:VICTORY_FIDELITYFX_DIR = $bundledFfx
}

$settings = @{
    VICTORY_WINDOW_MAX           = '1920x1080'
    VICTORY_TEXTURE_NO_WAIT      = '1'
    VICTORY_RELAY                = '2'
    VICTORY_WIDE_BACK            = '1'
    VICTORY_CARD_REHASH_RUNS     = '1'
    VICTORY_JOIN_COPIES          = '1'
    VICTORY_INDIRECT_WINDOW      = '1'
    VICTORY_RELAY_COPY           = '1'
    VICTORY_CARD_STEPS           = '2'
    VICTORY_INDIRECT_BATCH       = '2'
    VICTORY_MAP_THREADS          = '1'
    VICTORY_TITLE_PRIORITIES     = '0'
    VICTORY_CARD_AWAKE           = '1'
    VICTORY_SHOW_AFTER           = '1'
    VICTORY_TABLE_TEMPLATES      = '0'
    VICTORY_AMBIENT              = '0.8'
    VICTORY_AMBIENT_AIR          = '1.5'
    VICTORY_RESIDENCY            = '1'
    VICTORY_COMMIT_VALVE         = '1'
    VICTORY_VRAM_POLICY          = '1'
    VICTORY_POOL_BLOCK_MB        = '32'
    VICTORY_POOL_EVACUATE        = '1'
    VICTORY_POOL_REPACK          = '1'
    VICTORY_CARD_BUFFERS_MIN_KB  = '256'
    VICTORY_TEXTURE_STAGE_MS     = '12'
}

if ($Build -eq 'diag') {
    $settings.VICTORY_LOG = 'info'
    $settings.VICTORY_D3D12_DRED = if ($DredLight) { 'light' } else { 'faults' }
    $settings.VICTORY_MEMORY_MAP = if ($MemoryMap) { '1' } else { '0' }
} else {
    $settings.VICTORY_LOG = 'warn,victory_gpu::host=info'
}

if ($Safe) {
    $settings.VICTORY_UNDER_WIDE = '0'
    $settings.VICTORY_LAND_ECHO = '0'
} else {
    $settings.VICTORY_THIN = '1'
    $settings.VICTORY_JOIN_PARTS = '8'
    $settings.VICTORY_UPLOAD_AHEAD = '1'
    $settings.VICTORY_PLACED_ORDER = '1'
    $settings.VICTORY_GPU_ONLY = '1'
    $settings.VICTORY_ASYNC_ALIAS = '1'
    $settings.VICTORY_PIPELINE_WAIT_MS = '50'
    $settings.VICTORY_PIPELINE_BOOK = '1'
    $settings.VICTORY_DSTORAGE_PRIORITY = 'below'
    $settings.VICTORY_PICKED_WRITES = '2'
    $settings.VICTORY_PRECISE_BARRIERS = '1'
    $settings.VICTORY_UP_QUEUE = '1'
    $settings.VICTORY_JOIN_BARRIERS = '1'
    $settings.VICTORY_WIDE_SPIN = '200'
    $settings.VICTORY_SEND_STAGE = '1'
    $settings.VICTORY_TITLE_SUBMIT_MERGE = '1'
    $settings.VICTORY_BAKE_PICKS = '1'

    # Renderer Ports #1, #2, #6, #7 + aligned constant ring (zero shader-cache change unless -Cbv is requested).
    $settings.VICTORY_PORT_CONSTANTS = '1'
    $settings.VICTORY_PORT_DESCRIPTORS = '1'
    $settings.VICTORY_PORT_GUARD = '1'
    $settings.VICTORY_PORT_JOURNAL = '1'
    $settings.VICTORY_TITLE_CBV_ALIGN = '256'
    $settings.VICTORY_TITLE_RING_PAGES = '64'
    $settings.VICTORY_TITLE_PUMP_RETIRE = '1'
    $settings.VICTORY_TITLE_PUMP_POLL = '1'
    $settings.VICTORY_TITLE_PUMP_WAIT_US = '1500'
    $settings.VICTORY_TITLE_POLL_MID = '1'

    # Tuned for 6C/12T CPU (12 logical cores: give THIN/WIDE headroom without oversubscribing on 16 GB compact hosts).
    $settings.VICTORY_THIN_THREADS = '8'
    $settings.VICTORY_LAND_THREADS = '4'
    $settings.VICTORY_WIDE_THREADS = '6'
    $settings.VICTORY_VIEW_THREADS = '4'
    $settings.VICTORY_UNDER_THREADS = '4'
}

if ($Cbv) { $settings.VICTORY_PORT_CBV = '1' }

if ($Quality -eq 'perf') {
    $settings.VICTORY_TITLE_QUALITY = 'volumetricsQuality=1,volumetricsLightingQuality=0,scatteringVolumeQuality=0,waterQuality=1,waterLightingQuality=1,waterReflectionQuality=0,waterRefractionQuality=0,waterSimulationQuality=1,directionalShadowQuality=1,localShadowQuality=0,mirrorQuality=0,tessellation=1,decalQuality=1,hairQuality=1'
} elseif ($Quality -eq 'low') {
    $settings.VICTORY_TITLE_QUALITY = 'volumetricsQuality=0,volumetricsLightingQuality=0,scatteringVolumeQuality=0,waterQuality=0,waterLightingQuality=0,waterReflectionQuality=0,waterRefractionQuality=0,waterSimulationQuality=0,directionalShadowQuality=1,localShadowQuality=0,mirrorQuality=0,tessellation=0,decalQuality=0,hairQuality=0,lightingQuality=0,particleQuality=0,particleLightingQuality=0,terrainShadowQuality=0,treeQuality=0'
}

if ($SoftPages -and -not $NoSoftPages) {
    $settings.VICTORY_SOFT_PAGES = '1'
    $settings.VICTORY_SOFT_TITLE_MAPS = '2'
    $settings.VICTORY_SOFT_WRITE_PAGES = '1'
    if (-not $Safe) {
        $settings.VICTORY_INDIRECT_BATCH_WIDE = '1'
        $settings.VICTORY_CLAMP_SCAN = '1'
        $settings.VICTORY_JOIN_SEND = '1'
    }
}

if ($Stream) {
    $settings.VICTORY_TITLE_STREAM_RING = '32'
    $settings.VICTORY_TITLE_TEX_JOB_CAPS = '2'
}

if ($Panel) { $settings.VICTORY_PANEL = '1' }
if ($Borderless) { $settings.VICTORY_BORDERLESS = '1' }
if ($Kbm) { $settings.VICTORY_KBM_GTA = '1' }
if ($SkipBink) { $settings.VICTORY_SKIP_BINK = '1' }
if ($DebugLayer) { $settings.VICTORY_D3D12_DEBUG = '1' }
if (-not $NoRayTracing -or $RayTracing) { $settings.VICTORY_BVH_BUILDER = '1' }

if ($Output) {
    $resolvedOutput = switch ($Output.Trim().ToLowerInvariant()) {
        '720p'   { '1280x720' }
        '936p'   { '1664x936' }
        '1080p'  { '1920x1080' }
        '1440p'  { '2560x1440' }
        '2k'     { '2560x1440' }
        '4k'     { '3840x2160' }
        '2160p'  { '3840x2160' }
        'auto'   { 'auto' }
        'native' { 'native' }
        default  { $Output.Trim() }
    }
    $settings.VICTORY_OUTPUT = $resolvedOutput
    if ($resolvedOutput -match '^\d+[xX]\d+$') {
        $settings.VICTORY_DISPLAY_MODE = $resolvedOutput
    }
}
if ($RenderScale) { $settings.VICTORY_RENDER_SCALE = $RenderScale.Trim() }

if ($Fsr3) {
    if ($Fsr4K -and $Fsr4K -ne $Fsr3) {
        Write-Host "-Fsr3 $Fsr3 and -Fsr4K $Fsr4K conflict; pick one profile."
        exit 2
    }
    $Fsr4K = $Fsr3
    $FsrVersion = '3'
}
if ($Fsr4K) {
    $settings.VICTORY_FSR_4K = $Fsr4K.Trim().ToLowerInvariant()
    $settings.VICTORY_FSR_VERSION = $FsrVersion
}
if ($FrameGen) {
    if (-not $Fsr4K) {
        Write-Host "-FrameGen requires -Fsr3 or -Fsr4K."
        exit 2
    }
    $settings.VICTORY_FSR_FRAMEGEN = '1'
}

if ($FpsCap) {
    $settings.VICTORY_FRAME_INTERVAL_MS = switch ($FpsCap.Trim()) {
        '0'  { '0' }
        '30' { '33.333' }
        '40' { '25.000' }
        '60' { '16.667' }
        default { $FpsCap.Trim() }
    }
} elseif ($FrameGen) {
    $settings.VICTORY_FRAME_INTERVAL_MS = '33.333'
} else {
    $settings.VICTORY_FRAME_INTERVAL_MS = '0'
}

foreach ($k in $More.Keys) { $settings[$k] = [string]$More[$k] }
foreach ($k in $settings.Keys) { Set-Item "Env:$k" $settings[$k] }

if ($Shaders) {
    Write-Host "Translating shaders (`$env:VICTORY_CACHE_DIR = $($env:VICTORY_CACHE_DIR))..."
    Push-Location $repoRoot
    try {
        & $victory shaders --jobs 6
        exit $LASTEXITCODE
    } finally {
        Pop-Location
    }
}

if ($Warm) {
    Write-Host "Pre-warming driver pipelines (`$env:VICTORY_CACHE_DIR = $($env:VICTORY_CACHE_DIR))..."
    Push-Location $repoRoot
    try {
        if ($WarmAll) {
            & $victory warm --jobs 6
        } else {
            & $victory warm --used --jobs 6
        }
        $warmCode = $LASTEXITCODE
        if (-not $Exe) { exit $warmCode }
        if ($warmCode -ne 0) {
            Write-Host "warning: victory warm returned exit code $warmCode"
        }
    } finally {
        Pop-Location
    }
}

$logDir = Split-Path -Parent $LogFile
if ($logDir) { New-Item -ItemType Directory -Force -Path $logDir | Out-Null }

$Exe = (Resolve-Path $Exe).Path
$resParts = @()
if ($settings.ContainsKey('VICTORY_OUTPUT')) { $resParts += "out=$($settings['VICTORY_OUTPUT'])" } else { $resParts += 'console-default' }
if ($settings.ContainsKey('VICTORY_RENDER_SCALE')) { $resParts += "scale=$($settings['VICTORY_RENDER_SCALE'])" }
if ($settings.ContainsKey('VICTORY_FSR_4K')) { $resParts += "fsr$($settings['VICTORY_FSR_VERSION'])=$($settings['VICTORY_FSR_4K'])" }
if ($settings.ContainsKey('VICTORY_FSR_FRAMEGEN')) { $resParts += 'fg=1' }
$resBanner = $resParts -join ', '
Write-Host "Running [$Build] ($Console, $resBanner, RT=$($settings.ContainsKey('VICTORY_BVH_BUILDER'))) -> log: $LogFile"
Write-Host "Cache: $($env:VICTORY_CACHE_DIR)"

$logStream = [System.IO.File]::Open($LogFile, [System.IO.FileMode]::Create, [System.IO.FileAccess]::Write, [System.IO.FileShare]::ReadWrite)
$writer = New-Object System.IO.StreamWriter($logStream, [System.Text.UTF8Encoding]::new($false))
$writer.AutoFlush = $true
$prevEap = $ErrorActionPreference
$ErrorActionPreference = 'Continue'
$code = 0
Push-Location $repoRoot
try {
    & $victory run $Exe --console $Console --execute 2>&1 | ForEach-Object {
        $line = if ($_ -is [System.Management.Automation.ErrorRecord]) {
            $_.ToString()
        } else {
            [string]$_
        }
        $writer.WriteLine($line)
        [Console]::Out.WriteLine($line)
    }
    $code = $LASTEXITCODE
} finally {
    $ErrorActionPreference = $prevEap
    Pop-Location
    $writer.Dispose()
    $logStream.Dispose()
    foreach ($k in $settings.Keys) { Remove-Item "Env:$k" -ErrorAction SilentlyContinue }
}
exit $code
