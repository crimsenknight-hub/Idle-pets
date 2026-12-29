& {
    param([string] $Action = $env:PITTERPAT_ACTION)
    $ErrorActionPreference = 'Stop'
    $ProgressPreference = 'SilentlyContinue'
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor 3072

    $from = 'https://github.com/crimsenknight-hub/Idle-pets/releases/latest/download'
    if ($env:PITTERPAT_FROM) { $from = $env:PITTERPAT_FROM }
    if ($from -notlike 'https://*') { throw "Downloads only over https, not from $from" }
    $file = 'IdlePets-windows-x64.zip'
    $folder = Join-Path $env:LOCALAPPDATA 'Programs\IdlePets'
    $exe = Join-Path $folder 'pitterpat.exe'
    $shortcut = Join-Path ([Environment]::GetFolderPath('Programs')) 'Desktop Freeloaders.lnk'
    $path = [Environment]::GetEnvironmentVariable('Path', 'User')
    $others = @($path -split ';' | Where-Object { $_ -and $_ -ne $folder })

    if (Test-Path $exe) {
        Start-Process $exe 'quit' -Wait
        Get-Process pitterpat -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $exe } | Wait-Process -Timeout 10
    }

    if ($Action -eq 'uninstall') {
        if (Test-Path $exe) {
            Start-Process $exe 'autostart off' -Wait
        }
        Remove-Item $folder, $shortcut, (Join-Path $env:APPDATA 'pitterpat') -Recurse -Force -ErrorAction SilentlyContinue
        [Environment]::SetEnvironmentVariable('Path', ($others -join ';'), 'User')
        Write-Host 'Desktop Freeloaders is gone. Bye!'
        return
    }

    $temp = Join-Path ([IO.Path]::GetTempPath()) ([Guid]::NewGuid())
    New-Item -ItemType Directory $temp | Out-Null
    try {
        $zip = Join-Path $temp $file
        $sums = Join-Path $temp 'SHA256SUMS'
        Invoke-WebRequest "$from/$file" -OutFile $zip -UseBasicParsing
        Invoke-WebRequest "$from/SHA256SUMS" -OutFile $sums -UseBasicParsing
        $line = Get-Content $sums | Where-Object { $_.EndsWith(" $file") }
        if (-not $line -or ($line -split ' ')[0] -ine (Get-FileHash $zip -Algorithm SHA256).Hash) {
            throw 'The download is damaged, please try again.'
        }
        New-Item -ItemType Directory $folder -Force | Out-Null
        Expand-Archive $zip $folder -Force
    } finally {
        Remove-Item $temp -Recurse -Force
    }

    $link = (New-Object -ComObject WScript.Shell).CreateShortcut($shortcut)
    $link.TargetPath = $exe
    $ico = Join-Path $folder 'pitterpat.ico'
    if (Test-Path $ico) { $link.IconLocation = $ico }
    $link.Save()
    [Environment]::SetEnvironmentVariable('Path', (($others + $folder) -join ';'), 'User')
    Start-Process $exe
    Write-Host 'Desktop Freeloaders is on its way. Look in your tray to change its animal, or to stop it.'
}
