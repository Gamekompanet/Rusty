$ErrorActionPreference = 'Stop'
# Test the real updater worker in a disposable directory using a harmless fixture.
$root = Join-Path $env:RUNNER_TEMP "rusty-update-$([guid]::NewGuid().ToString('N'))"
New-Item -ItemType Directory -Force $root | Out-Null
$target = Join-Path $root "rusty.exe"
$worker = Join-Path $root "update-worker.exe"
$staged = Join-Path $root ".rusty-test.pending.exe"
$testSource = Join-Path $root "fixture.rs"
$marker = Join-Path $root "relaunched.txt"
Copy-Item target/release/rusty-windows.exe $target
Copy-Item target/release/rusty-windows.exe $worker
Set-Content -Encoding UTF8 $testSource 'fn main(){std::fs::write("relaunched.txt","new version launched").unwrap();}'
rustc --crate-name rusty_relaunch_fixture -O $testSource -o $staged
if ($LASTEXITCODE -ne 0) { throw 'Fixture compilation failed' }
$hash = (Get-FileHash $staged -Algorithm SHA256).Hash.ToLowerInvariant()
# An actual Windows DLL/EXE rename is exercised, not merely a version comparison.
$argsList = @('--apply-update', ('"' + $target + '"'), ('"' + $staged + '"'), $hash)
$p = Start-Process $worker -ArgumentList $argsList -PassThru
if (-not $p.WaitForExit(30000)) { Stop-Process -Id $p.Id -Force -ErrorAction SilentlyContinue; throw "Update worker timed out" }
if ($p.ExitCode -ne 0) { throw "Update worker failed: $($p.ExitCode)" }
for ($i=0; $i -lt 50 -and -not (Test-Path $marker); $i++) { Start-Sleep -Milliseconds 100 }
if (-not (Test-Path $marker)) { throw "The new executable was not automatically launched" }
if ((Get-Content $marker -Raw).Trim() -ne 'new version launched') { throw "Bad marker" }
if ((Get-FileHash $target -Algorithm SHA256).Hash.ToLowerInvariant() -ne $hash) { throw "Wrong executable installed" }
if ((Test-Path $staged) -or (Test-Path ($target + '.rusty-old'))) { throw "Unexpected leftover staged executable or backup" }
Write-Host "Windows self-update OK: worker replaced the binary and the new executable started automatically."
Remove-Item -Recurse -Force $root -ErrorAction SilentlyContinue
