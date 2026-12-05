<#
.SYNOPSIS
    Fetch the Winapp2 cleaner databases into .\databases\ for vanish.

.DESCRIPTION
    These files are NOT part of this repository. Winapp2.ini is licensed
    CC-BY-SA-4.0, which is incompatible with redistributing it inside a
    PolyForm-Noncommercial project, and Winapp3.ini asks that you contact its
    maintainers before redistributing it. Fetching them for your own machine is
    fine; bundling them into a build you hand to someone else is not.

    Read NOTICE before you redistribute anything that includes these files.

.PARAMETER Aggressive
    Also fetch Winapp3.ini. It contains entries the upstream project documents
    as dangerous. Read the file header before enabling it in vanish.

.PARAMETER Force
    Overwrite files that already exist.

.EXAMPLE
    .\scripts\fetch_databases.ps1

.EXAMPLE
    .\scripts\fetch_databases.ps1 -Aggressive
#>
[CmdletBinding()]
param(
    [switch]$Aggressive,
    [switch]$Force
)

$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path -Parent $PSScriptRoot
$dest = Join-Path $repoRoot 'databases'
New-Item -ItemType Directory -Force -Path $dest | Out-Null

$sources = @(
    @{
        Name = 'Winapp2.ini'
        Url  = 'https://raw.githubusercontent.com/MoscaDotTo/Winapp2/master/Winapp2.ini'
        Note = 'CC-BY-SA-4.0'
    }
)
if ($Aggressive) {
    $sources += @{
        Name = 'Winapp3.ini'
        Url  = 'https://raw.githubusercontent.com/MoscaDotTo/Winapp2/master/Winapp3/Winapp3.ini'
        Note = 'CC-BY-SA-4.0 - aggressive entries, ask before redistributing'
    }
}

foreach ($s in $sources) {
    $target = Join-Path $dest $s.Name
    if ((Test-Path $target) -and -not $Force) {
        Write-Host "skip  $($s.Name)  (exists; use -Force to replace)"
        continue
    }
    Write-Host "get   $($s.Name)  from $($s.Url)"
    Invoke-WebRequest -Uri $s.Url -OutFile $target -UseBasicParsing

    $head = Get-Content $target -TotalCount 12
    if (-not ($head -match 'CC-BY-SA')) {
        Write-Warning "$($s.Name) does not look like the Winapp2 database (no CC-BY-SA header). Check what you downloaded."
    }
    $entries = (Select-String -Path $target -Pattern '^\[.+\]$' -AllMatches).Count
    Write-Host ("      {0}  {1:N0} entries  {2}" -f $s.Name, $entries, $s.Note)
}

Write-Host ''
Write-Host 'Databases in place. vanish reads them from .\databases\ automatically.'
Write-Host 'These files are git-ignored and must not be committed. See NOTICE.'
