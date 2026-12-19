param([string]$Sdk = "$env:LOCALAPPDATA/Android/Sdk")
$ErrorActionPreference = 'Stop'
$Here = $PSScriptRoot
$Out = Join-Path $Here 'target'
New-Item -ItemType Directory -Force "$Out/classes", "$Out/dex" | Out-Null
$Android = Join-Path $Sdk 'platforms/android-36/android.jar'
$D8 = Join-Path $Sdk 'build-tools/36.0.0/d8.bat'
$SavedErrorPreference = $ErrorActionPreference
try {
    $ErrorActionPreference = 'Continue'
    $JavacOutput = @(& javac --release 8 -encoding UTF-8 -classpath $Android -d "$Out/classes" "$Here/WsdMulticastLock.java" 2>&1)
    $JavacCode = $LASTEXITCODE
} finally {
    $ErrorActionPreference = $SavedErrorPreference
}
if ($JavacCode -ne 0) {
    $JavacOutput | ForEach-Object { Write-Host $_ }
    throw 'javac failed'
}
& jar cf "$Out/wsdlock.jar" -C "$Out/classes" .
if ($LASTEXITCODE) { throw 'jar failed' }
& $D8 --min-api 28 --lib $Android --output "$Out/dex" "$Out/wsdlock.jar"
if ($LASTEXITCODE) { throw 'd8 failed' }
Copy-Item -LiteralPath "$Out/dex/classes.dex" -Destination "$Here/../../bin/smbwsdlock.dex"
Write-Host "Built $Here/../../bin/smbwsdlock.dex"
