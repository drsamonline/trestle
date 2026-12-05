<#
.SYNOPSIS
    Build every tool and copy the binaries into <tool>\bin\.

.DESCRIPTION
    The release profile is defined in the root Cargo.toml: opt-level 3, LTO,
    one codegen unit, panic=abort, symbols stripped. Two binaries come out per
    tool - the console CLI and the windows-subsystem GUI.

    Binaries land in target\release and are copied to <tool>\bin\ so the paths
    in each tool's README are true. bin\*.exe is git-ignored: binaries are
    release assets, not source.

.PARAMETER Debug
    Build the debug profile instead.

.EXAMPLE
    .\scripts\package.ps1
#>
[CmdletBinding()]
param([switch]$Debug)

$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path -Parent $PSScriptRoot
Push-Location $repoRoot
try {
    $profile = if ($Debug) { 'debug' } else { 'release' }
    $flag = if ($Debug) { @() } else { @('--release') }

    Write-Host "building ($profile)..."
    & cargo build --workspace @flag
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed with exit code $LASTEXITCODE" }

    $tools = @('frame','ignite','medix','purge','servant','sonar',
                 'swift','titan','trim','unveil','uproot','vanish')
    $copied = 0
    foreach ($s in $tools) {
        $binDir = Join-Path $repoRoot "$s\bin"
        New-Item -ItemType Directory -Force -Path $binDir | Out-Null
        foreach ($n in @("$s.exe", "$s-gui.exe")) {
            $src = Join-Path $repoRoot "target\$profile\$n"
            if (Test-Path $src) {
                Copy-Item $src $binDir -Force
                $copied++
            } else {
                Write-Warning "missing $src"
            }
        }
    }
    Write-Host "copied $copied binaries into <tool>\bin\"
} finally {
    Pop-Location
}
