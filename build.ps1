#!/usr/bin/env pwsh
#Requires -Version 5.1
<#
.SYNOPSIS
    Build all Rust WASM crates and optionally serve the demo page.
.EXAMPLE
    .\build.ps1               # build both WASM crates
    .\build.ps1 -Serve        # build + start a local dev server
    .\build.ps1 -Release      # optimised (smaller .wasm)
    .\build.ps1 -Crate nlp    # build only nlp-lab
#>
param(
    [switch]$Serve,
    [switch]$Release,
    [ValidateSet("all","renderer","nlp")]
    [string]$Crate = "all"
)

Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

function Check-Tool($tool) {
    if (-not (Get-Command $tool -ErrorAction SilentlyContinue)) {
        Write-Error "Missing tool: $tool.  Install it and try again."
        exit 1
    }
}

Write-Host "`n=== Rust WASM Lab — Build Script ===" -ForegroundColor Cyan

# ── Prerequisites ─────────────────────────────────────────────
Check-Tool "cargo"
Check-Tool "wasm-pack"

$profile = if ($Release) { "--release" } else { "--dev" }

# ── Build wasm-renderer ───────────────────────────────────────
if ($Crate -in @("all","renderer")) {
    Write-Host "`n[1/2] Building wasm-renderer ..." -ForegroundColor Yellow
    wasm-pack build crates/wasm-renderer --target web $profile
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    Write-Host "  -> crates/wasm-renderer/pkg/" -ForegroundColor Green
}

# ── Build nlp-lab ──────────────────────────────────────────────
if ($Crate -in @("all","nlp")) {
    Write-Host "`n[2/2] Building nlp-lab ..." -ForegroundColor Yellow
    wasm-pack build crates/nlp-lab --target web $profile
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    Write-Host "  -> crates/nlp-lab/pkg/" -ForegroundColor Green
}

Write-Host "`n Build complete!" -ForegroundColor Green

# ── Optional dev server ────────────────────────────────────────
if ($Serve) {
    Write-Host "`nStarting dev server on http://localhost:8080 ..." -ForegroundColor Cyan
    Write-Host "Press Ctrl+C to stop.`n"

    if (Get-Command "python" -ErrorAction SilentlyContinue) {
        python -m http.server 8080 --directory .
    } elseif (Get-Command "npx" -ErrorAction SilentlyContinue) {
        npx serve . -p 8080
    } else {
        Write-Warning "Install Python or Node.js to use the dev server."
        Write-Host "Or open web/index.html directly in a browser that supports ES modules."
    }
}
