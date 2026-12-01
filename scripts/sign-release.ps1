<#
.SYNOPSIS
  Script preparado para firma de código Authenticode / Azure Trusted Signing de SnapVault (Windows 11).
  Evita avisos de Microsoft Defender SmartScreen en binarios de producción e instaladores NSIS/MSI.

.DESCRIPTION
  Soporta dos modos:
  1. Azure Trusted Signing (`azuresigntool` / `signtool.exe` + `Azure.CodeSigning.Dlib.dll`).
  2. Certificado PFX estándar EV/OV (`CERT_PFX_PATH` + `CERT_PFX_PASSWORD`).
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [string]$FilePath
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

if (-not (Test-Path $FilePath)) {
    throw "No existe el binario o instalador a firmar: $FilePath"
}

$signtool = Get-Command "signtool.exe" -ErrorAction SilentlyContinue

if ($env:AZURE_TRUSTED_SIGNING_DLIB -and $env:AZURE_TRUSTED_SIGNING_METADATA) {
    if (-not $signtool) { throw "signtool.exe es requerido para Azure Trusted Signing." }
    Write-Host "Firmando '$FilePath' mediante Azure Trusted Signing..."
    & $signtool.Source sign `
        /v /debug /fd SHA256 `
        /tr "http://timestamp.acs.microsoft.com" /td SHA256 `
        /dlib $env:AZURE_TRUSTED_SIGNING_DLIB `
        /dmdf $env:AZURE_TRUSTED_SIGNING_METADATA `
        $FilePath
    exit $LASTEXITCODE
}

if ($env:CERT_PFX_PATH -and $env:CERT_PFX_PASSWORD) {
    if (-not $signtool) { throw "signtool.exe es requerido para firma Authenticode PFX." }
    Write-Host "Firmando '$FilePath' mediante certificado Authenticode SHA-256..."
    & $signtool.Source sign `
        /fd SHA256 `
        /tr "http://timestamp.digicert.com" /td SHA256 `
        /f $env:CERT_PFX_PATH `
        /p $env:CERT_PFX_PASSWORD `
        $FilePath
    exit $LASTEXITCODE
}

Write-Host "Aviso: Variables de firma (AZURE_TRUSTED_SIGNING_* o CERT_PFX_*) no definidas; omitiendo firma local."
exit 0
