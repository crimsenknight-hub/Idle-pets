param(
    [string] $Exe = "",
    [string] $Out = "",
    [string] $Version = ""
)

$ErrorActionPreference = 'Stop'
$here = Split-Path -Parent $MyInvocation.MyCommand.Path
$root = (Resolve-Path (Join-Path $here '..\..')).Path
if (-not $Exe) {
    $Exe = Join-Path $root 'target\x86_64-pc-windows-msvc\release\pitterpat.exe'
    if (-not (Test-Path $Exe)) {
        $Exe = Join-Path $root 'target\release\pitterpat.exe'
    }
}
if (-not (Test-Path $Exe)) { throw "Build pitterpat.exe first, then pass its path." }
if (-not $Out) { $Out = Join-Path $here 'DesktopFreeloaders.msix' }

$stage = Join-Path $env:TEMP ('idlepets-msix-' + [guid]::NewGuid().ToString('n'))
New-Item -ItemType Directory -Path $stage | Out-Null
New-Item -ItemType Directory -Path (Join-Path $stage 'Assets') | Out-Null
Copy-Item $Exe (Join-Path $stage 'pitterpat.exe')
Copy-Item (Join-Path $here 'AppxManifest.xml') (Join-Path $stage 'AppxManifest.xml')
if ($Version) {
    $manifest = Join-Path $stage 'AppxManifest.xml'
    (Get-Content -Raw $manifest) -replace '(<Identity[\s\S]*?)Version="[^"]+"', "`$1Version=`"$Version`"" | Set-Content $manifest
}
Copy-Item (Join-Path $here 'Assets\*') (Join-Path $stage 'Assets')
Copy-Item (Join-Path $root 'LICENSE') (Join-Path $stage 'LICENSE')
Copy-Item (Join-Path $root 'NOTICE.md') (Join-Path $stage 'NOTICE.md')
Copy-Item (Join-Path $root 'crates\web\fonts\OFL.txt') (Join-Path $stage 'FONT-LICENSE-OFL.txt')

$makeappx = Get-Command makeappx.exe -ErrorAction SilentlyContinue
if (-not $makeappx) {
    $kits = Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10\bin'
    $found = Get-ChildItem $kits -Recurse -Filter makeappx.exe -ErrorAction SilentlyContinue |
        Where-Object { $_.FullName -match '\\x64\\makeappx\.exe$' } |
        Sort-Object FullName -Descending |
        Select-Object -First 1
    if (-not $found) { throw 'makeappx.exe was not found. Install the Windows 10 or 11 SDK.' }
    $makeappx = $found.FullName
} else {
    $makeappx = $makeappx.Source
}

if (Test-Path $Out) { Remove-Item $Out }
& $makeappx pack /d $stage /p $Out /o
if ($LASTEXITCODE -ne 0) { throw "makeappx failed with $LASTEXITCODE" }
Remove-Item $stage -Recurse -Force
Write-Output $Out
