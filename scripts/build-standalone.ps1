# Packages Trunk's dist/ output into a single 100% offline-ready HTML file
# that runs directly in any modern browser (including double-click via file://)
# with zero external network requests or local web server required.
param(
    [string]$DistDir = "dist",
    [string]$OutFile = "dist/peso-cagayan-awarding-reveal-standalone.html"
)

$ErrorActionPreference = "Stop"
$utf8NoBom = New-Object System.Text.UTF8Encoding($false)

$cssPath = Join-Path $DistDir "styles.css"
$jsPath = Join-Path $DistDir "peso-cagayan-awarding-reveal.js"
$wasmPath = Join-Path $DistDir "peso-cagayan-awarding-reveal_bg.wasm"

foreach ($p in @($cssPath, $jsPath, $wasmPath)) {
    if (-not (Test-Path $p)) {
        throw "Missing build artifact: $p. Run 'trunk build --release' first."
    }
}

$css = [System.IO.File]::ReadAllText((Resolve-Path $cssPath), $utf8NoBom)
$js = [System.IO.File]::ReadAllText((Resolve-Path $jsPath), $utf8NoBom)
$wasmBytes = [System.IO.File]::ReadAllBytes((Resolve-Path $wasmPath))
$wasmB64 = [System.Convert]::ToBase64String($wasmBytes)

# Escape any accidental </script> sequence inside JS glue
$jsSafe = $js -replace '</script>', '<\/script>'
# Strip ES module export statements so we can run inside an inline module or blob URL cleanly
$jsB64 = [System.Convert]::ToBase64String($utf8NoBom.GetBytes($js))

$html = @"
<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1.0" />
  <title>PESO Cagayan Awarding Reveal — Cagayan Employment Partners Summit</title>
  <style>
$css
  </style>
</head>
<body>
  <noscript>WebAssembly and JavaScript are required to run the PESO Cagayan Awarding Reveal.</noscript>
  <script type="module">
    const jsBytes = Uint8Array.from(atob("$jsB64"), c => c.charCodeAt(0));
    const jsBlobUrl = URL.createObjectURL(new Blob([jsBytes], { type: "text/javascript" }));
    const { default: init, ...bindings } = await import(jsBlobUrl);
    URL.revokeObjectURL(jsBlobUrl);

    const wasmBytes = Uint8Array.from(atob("$wasmB64"), c => c.charCodeAt(0));
    const wasm = await init({ module_or_path: wasmBytes });
    window.wasmBindings = bindings;
    dispatchEvent(new CustomEvent("TrunkApplicationStarted", { detail: { wasm } }));
  </script>
</body>
</html>
"@

[System.IO.File]::WriteAllText((Join-Path (Get-Location) $OutFile), $html, $utf8NoBom)
$sizeKb = [Math]::Round((Get-Item $OutFile).Length / 1024, 1)
Write-Host "Built standalone offline bundle: $OutFile ($sizeKb KB)"

