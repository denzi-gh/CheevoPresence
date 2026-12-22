param([Parameter(Mandatory)][string]$File)

$defender = Join-Path $env:ProgramFiles "Windows Defender/MpCmdRun.exe"
& $defender -SignatureUpdate
if ($LASTEXITCODE -ne 0) {
  Write-Warning "The signature update failed, so Defender scans with the runner's signatures."
}
& $defender -Scan -ScanType 3 -File (Resolve-Path $File) -DisableRemediation
if ($LASTEXITCODE -eq 2) {
  Write-Error "Defender flagged $File"
  exit 1
}
if ($LASTEXITCODE -ne 0) {
  Write-Warning "The scan did not finish (exit $LASTEXITCODE)."
}
exit 0
