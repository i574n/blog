$ErrorActionPreference = "Stop"
. (Join-Path $PSScriptRoot 'common.ps1')

$url = git -C $BlogRoot ls-remote --get-url
$owner = ($url -split '/' | Select-Object -Last 2 | Select-Object -First 1) -replace '\.git$', ''
$domain = ($url -split '/' | Select-Object -Last 3 | Select-Object -First 1)
$RigRoot = [IO.Path]::GetFullPath((Join-Path $SpiralRoot '../rig'))
foreach ($sibling in @(@{ Name = 'spiral'; Root = $SpiralRoot; Args = @('--recurse-submodules') }, @{ Name = 'rig'; Root = $RigRoot; Args = @('--depth', '1') })) {
    if (!(Test-Path (Join-Path $sibling.Root '.git'))) {
        git clone @($sibling.Args) "https://$domain/$owner/$($sibling.Name).git" $sibling.Root
        if ($LASTEXITCODE -ne 0) { throw "init.ps1 / git clone $($sibling.Name) failed (exit code $LASTEXITCODE)" }
    }
}
Assert-SpiralBeside
. (Join-Path $SpiralRoot 'scripts/core.ps1')

{ pwsh (Join-Path $SpiralRoot 'scripts/init-app-build.ps1') -fast 1 } | Invoke-Block
