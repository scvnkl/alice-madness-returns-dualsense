#Requires -Version 7.2
param([string]$Compiler = 'rustc.exe')
$ErrorActionPreference = 'Stop'
Push-Location -LiteralPath $PSScriptRoot
$oldPath = $env:PATH
try {
$target = 'i686-pc-windows-gnu'
$sysroot = & $Compiler --print sysroot
if ($LASTEXITCODE) {throw 'rustc not found'}
$tools = Join-Path $sysroot "lib\rustlib\$target\bin\self-contained"
$env:PATH="$tools;$env:PATH"
$opts=@('--edition=2021','--target',$target,'-C','link-self-contained=yes','-C','linker=i686-w64-mingw32-gcc.exe','-C','opt-level=2','-C','strip=symbols','-C','link-arg=-Wl,--no-insert-timestamp',"--remap-path-prefix=$HOME=/home","--remap-path-prefix=$sysroot=/rust")
New-Item -ItemType Directory -Force -Path .\dist,.\build | Out-Null
if (Get-Process AlicePad,AliceMadnessReturns -ErrorAction SilentlyContinue) {throw 'Close Alice and AlicePad first'}
& $Compiler @opts --crate-type cdylib .\src\adapter.rs -C panic=abort -C link-arg=src/alice.def -o .\dist\xinput1_3.dll
if ($LASTEXITCODE) {throw 'Adapter compilation failed'}
Copy-Item -LiteralPath .\dist\xinput1_3.dll -Destination .\build\xinput1_3.dll
& $Compiler @opts .\src\check.rs -o .\build\check.exe
if ($LASTEXITCODE) {throw 'Interface test compilation failed'}
& .\build\check.exe
if ($LASTEXITCODE) {throw 'Interface test failed'}
& $Compiler @opts --test .\src\main.rs -o .\build\tests.exe
if ($LASTEXITCODE) {throw 'Test compilation failed'}
& .\build\tests.exe
if ($LASTEXITCODE) {throw 'Tests failed'}
& $Compiler @opts .\src\main.rs -o .\dist\AlicePad.exe
if ($LASTEXITCODE) {throw 'Compilation failed'}
& $Compiler @opts .\src\status.rs -o .\build\status.exe
if ($LASTEXITCODE) {throw 'Status compilation failed'}
} finally { $env:PATH = $oldPath; Pop-Location }
