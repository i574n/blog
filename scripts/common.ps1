$BlogRoot = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$SpiralRoot = [IO.Path]::GetFullPath((Join-Path $BlogRoot '../spiral'))

function Assert-SpiralBeside {
    if (!(Test-Path (Join-Path $SpiralRoot 'lib/spiral/lib.ps1'))) {
        throw "blog builds against spiral cloned beside it, expected at ${SpiralRoot}: run pwsh scripts/init.ps1"
    }
}

function Get-BlogTargetDir([Parameter(Mandatory)] [string] $Name) {
    $dir = Join-Path $BlogRoot "target/build/$Name"
    New-Item -ItemType Directory -Force $dir | Out-Null
    $dir
}

function Invoke-SpiralTests([Parameter(Mandatory)] [string] $PackageDir, [Parameter(Mandatory)] [string[]] $Modules) {
    $notebooks = Join-Path (Get-BlogTargetDir (Split-Path $PackageDir -Leaf)) 'notebooks'
    New-Item -ItemType Directory -Force $notebooks | Out-Null
    $saved = $env:SPIRAL_CELLS_COMPILER, $env:SPIRAL_CELLS_WARM
    $env:SPIRAL_CELLS_COMPILER, $env:SPIRAL_CELLS_WARM = 'process', '0'
    $failed = [Collections.Generic.List[string]]::new()
    try {
        foreach ($module in $Modules) {
            $runner = @('', 'spi/' | ForEach-Object { Join-Path ($env:SPIRAL_CELLS_ROOT ? $env:SPIRAL_CELLS_ROOT : ((Test-Path ($cellsBesideRig = Join-Path $SpiralRoot '../rig/apps/cells')) ? $cellsBesideRig : (Join-Path $SpiralRoot 'apps/cells'))) "${_}run_grimoire.ps1" } | Where-Object { Test-Path $_ } | Select-Object -First 1 -OutVariable cellsRunner)[0]
            if (-not $runner) { throw "no cells runner (run_grimoire.ps1) under SPIRAL_CELLS_ROOT, rig/apps/cells or spiral/apps/cells beside ${SpiralRoot}: run pwsh scripts/init.ps1 to clone rig" }
            $ok = $true
            try { { pwsh -NoProfile -File $runner --path (Join-Path $PackageDir "$module.spi") --output-path (Join-Path $notebooks "$($module -replace '/', '_').spi.ipynb") --no-html --livemd } | Invoke-Block } catch { $ok = $false }
            if ($LASTEXITCODE) { $ok = $false }
            Write-Output "notebook $module $(if ($ok) { 'passed' } else { 'FAILED' })"
            if (-not $ok) { $failed.Add($module) }
        }
    } finally {
        $env:SPIRAL_CELLS_COMPILER, $env:SPIRAL_CELLS_WARM = $saved
    }
    if ($failed.Count) { throw "$($failed.Count) of $($Modules.Count) notebooks failed: $($failed -join ', ')" }
}
