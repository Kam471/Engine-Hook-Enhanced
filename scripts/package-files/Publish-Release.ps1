# Puts the four checked zips of update 3.2 and release-notes.md on the release page.
# Each zip comes from the downloads branch and has to be exactly the checked one. Uses your own GitHub sign-in (gh).
$ErrorActionPreference = 'Stop'
$repo = 'codyrainy1/Engine-Hook-Enhanced'
$tag = 'v3.2-enhanced-1'
$sha = [ordered]@{
    AVX2 = '9664f46e7a071e0fee03e6d6000a65e70f9decc04f83de4cf40f77386376ad8b'
    Zen3 = '3a9ad3d43c9a547c846c5140d6cc297c5367b6930cdf0195565b1eeafbeceb8f'
    Zen4 = '40492038f30433292a6538bd7f5a0d3cff9d6ae72ac814672a9792e2f14883c0'
    Zen5 = '63648e30c05710cd83632e3e964a26201cf998ff7df19e6214f19c1c4c116e27'
}
$gh = (Get-Command gh -ErrorAction SilentlyContinue).Source
if (-not $gh) { $gh = "$env:ProgramFiles\GitHub CLI\gh.exe" }
if (-not (Test-Path -LiteralPath $gh)) {
    Write-Host 'Installing the GitHub CLI...'
    winget install --id GitHub.cli -e --accept-source-agreements --accept-package-agreements
    if (-not (Test-Path -LiteralPath $gh)) { throw 'The GitHub CLI is not there. Get it from https://cli.github.com and run this again.' }
}
# (With 'Stop' a word on the error stream would end the script here.)
$ErrorActionPreference = 'Continue'
& $gh auth status --hostname github.com *> $null
$signedIn = $LASTEXITCODE -eq 0
$ErrorActionPreference = 'Stop'
if (-not $signedIn) {
    & $gh auth login --hostname github.com --git-protocol https --web
    if ($LASTEXITCODE -ne 0) { throw 'Not signed in to GitHub.' }
}
$out = Join-Path $PSScriptRoot '..\github-release'
New-Item -ItemType Directory -Force $out | Out-Null
$files = foreach ($k in $sha.Keys) {
    $f = Join-Path $out "Engine-Hook-Enhanced-$k.zip"
    if (-not (Test-Path -LiteralPath $f) -or (Get-FileHash -LiteralPath $f).Hash -ne $sha[$k]) {
        Write-Host "Downloading the checked $k package..."
        curl.exe -L --fail --retry 3 -# -o $f "https://github.com/$repo/raw/downloads/Engine-Hook-Enhanced-$k.zip"
        if ($LASTEXITCODE -ne 0 -or (Get-FileHash -LiteralPath $f).Hash -ne $sha[$k]) { throw "$k is not the expected file. Nothing on the release was changed." }
    }
    (Resolve-Path -LiteralPath $f).Path
}
Write-Host 'Uploading to the release page...'
& $gh release upload $tag $files --clobber --repo $repo
if ($LASTEXITCODE -ne 0) { throw 'The upload failed.' }
& $gh release edit $tag --repo $repo --notes-file (Join-Path $PSScriptRoot 'release-notes.md')
if ($LASTEXITCODE -ne 0) { throw 'The files are up, but the text of the release was not changed.' }
Write-Host "`nDone: https://github.com/$repo/releases/tag/$tag"
Start-Process "https://github.com/$repo/releases/tag/$tag"
