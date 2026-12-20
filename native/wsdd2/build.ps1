param([Parameter(Mandatory=$true)][string]$Ndk)
$ErrorActionPreference = 'Stop'
$Repo = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$Toolchain = Join-Path $Ndk 'toolchains/llvm/prebuilt/windows-x86_64/bin'
$Clang = Join-Path $Toolchain 'aarch64-linux-android28-clang.cmd'
if (-not (Test-Path -LiteralPath $Clang)) { throw 'NDK r30 API 28 clang wrapper not found' }
$Sources = @('wsdd2.c', 'wsd.c', 'llmnr.c') | ForEach-Object { Join-Path $PSScriptRoot $_ }
$Output = Join-Path $Repo 'bin/wsdd2'
& $Clang '-O2' '-s' '-Wl,-z,max-page-size=16384' '-Wl,-z,common-page-size=16384' @Sources '-o' $Output
if ($LASTEXITCODE -ne 0) { throw 'wsdd2 build failed' }
Write-Host "Built $Output"
