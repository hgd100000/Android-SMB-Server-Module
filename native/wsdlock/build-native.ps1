param([Parameter(Mandatory=$true)][string]$Ndk)
$ErrorActionPreference = 'Stop'
$Here = $PSScriptRoot
$Repo = Split-Path -Parent (Split-Path -Parent $Here)
$Clang = Join-Path $Ndk 'toolchains/llvm/prebuilt/windows-x86_64/bin/aarch64-linux-android29-clang.cmd'
if (-not (Test-Path -LiteralPath $Clang)) { throw 'NDK r30 API 29 ARM64 clang wrapper not found' }
$Output = Join-Path $Repo 'bin/smbwsdlock'
& $Clang '-O2' '-s' '-fPIE' '-pie' '-Wall' '-Wextra' `
    '-Wl,-z,max-page-size=16384' '-Wl,-z,common-page-size=16384' `
    (Join-Path $Here 'wsdlock.c') '-o' $Output '-lbinder_ndk' '-ldl'
if ($LASTEXITCODE -ne 0) { throw 'smbwsdlock build failed' }
Write-Host "Built $Output"
