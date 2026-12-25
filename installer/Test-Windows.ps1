$ErrorActionPreference = 'Stop'
$installer = (Resolve-Path 'artifacts/Nusa-Setup-x64.exe').Path
$location = Join-Path $env:RUNNER_TEMP ("Nusa QA " + [Guid]::NewGuid())
function Invoke-PackageCheck([string]$file, [string]$arguments) {
    $proc = Start-Process -FilePath $file -ArgumentList $arguments -PassThru
    if (!$proc.WaitForExit(90000)) {
        $proc.Kill()
        throw 'Installer timeout'
    }
    if ($proc.ExitCode -ne 0) { throw "Unexpected exit code $($proc.ExitCode)" }
}
Invoke-PackageCheck $installer ('/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /DIR="' + $location + '"')
$exe = Join-Path $location 'Nusa.exe'
if ((Get-FileHash $exe).Hash -ne (Get-FileHash artifacts/portable/Nusa.exe).Hash) {throw 'EXE mismatch'}
if ((Get-ChildItem (Join-Path $location 'Assets') -Filter '*.png').Count -ne 19) {throw 'Missing assets'}
$uninstall = (Get-ChildItem $location -Filter 'unins*.exe' | Select-Object -First 1).FullName
Invoke-PackageCheck $uninstall '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART'
if (Test-Path $exe) {throw 'Uninstall failed'}
Write-Output 'PASS per-user install, EXE hash, 19 assets, uninstall'
