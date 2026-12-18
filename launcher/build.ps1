param(
    [string]$OutDir = '',
    [switch]$PreviewOnly
)
$ErrorActionPreference = 'Stop'
$here = Split-Path -Parent $MyInvocation.MyCommand.Path
$csc = Join-Path $env:WINDIR 'Microsoft.NET\Framework64\v4.0.30319\csc.exe'
if (-not (Test-Path -LiteralPath $csc)) { throw "csc.exe not found: $csc" }
if (-not $OutDir) { $OutDir = Join-Path $here 'dist' }
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null

# 1) Sol-palette icon + brand PNGs
$iconTool = Join-Path $here 'build\MakeIcon.exe'
New-Item -ItemType Directory -Force -Path (Join-Path $here 'build') | Out-Null
New-Item -ItemType Directory -Force -Path (Join-Path $here 'assets') | Out-Null
& $csc /nologo /codepage:65001 /optimize+ /target:exe /r:System.dll /r:System.Drawing.dll /out:$iconTool (Join-Path $here 'MakeIcon.cs')
if ($LASTEXITCODE -ne 0) { throw "icon tool compile failed ($LASTEXITCODE)" }
& $iconTool (Join-Path $here 'assets')
if ($LASTEXITCODE -ne 0) { throw "icon generation failed ($LASTEXITCODE)" }

if ($PreviewOnly) { Write-Host 'preview only: icon assets rebuilt'; exit 0 }

# 2) launcher build (winexe, C# 5, no external dependencies)
$exe = Join-Path $OutDir 'Play Nacho Cheese.exe'
$cscArgs = @(
    '/nologo', '/codepage:65001', '/optimize+', '/target:winexe', '/platform:x64',
    ('/win32icon:' + (Join-Path $here 'assets\nacho-cheese.ico')),
    ('/win32manifest:' + (Join-Path $here 'app.manifest')),
    '/r:System.dll', '/r:System.Core.dll', '/r:System.Drawing.dll', '/r:System.Management.dll', '/r:System.Windows.Forms.dll',
    ('/out:' + $exe),
    (Join-Path $here 'NachoCheeseLauncher.cs')
)
& $csc @cscArgs
if ($LASTEXITCODE -ne 0) { throw "launcher compile failed ($LASTEXITCODE)" }
Write-Host ("built " + $exe + " (" + (Get-Item -LiteralPath $exe).Length + " bytes)")
$self = Start-Process -FilePath $exe -ArgumentList '--self-test' -Wait -PassThru
if ($self.ExitCode -ne 0) { throw "launcher self-test failed ($($self.ExitCode))" }
Write-Host 'self-test: pass'

# 3) render launcher preview PNGs headlessly via the launcher's --preview switch
$preview = Join-Path $here 'preview'
New-Item -ItemType Directory -Force -Path $preview | Out-Null
$proc = Start-Process -FilePath $exe -ArgumentList @('--preview', ('"' + $preview + '"')) -Wait -PassThru
if ($proc.ExitCode -ne 0) { throw "preview render failed ($($proc.ExitCode))" }
Get-ChildItem -LiteralPath $preview -File | ForEach-Object { "  preview: $($_.Name) $($_.Length) B" }
Get-FileHash -Algorithm SHA256 -LiteralPath $exe | ForEach-Object { "SHA256: $($_.Hash)" }
