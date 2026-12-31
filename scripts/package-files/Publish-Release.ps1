# Puts the four checked zips of update 3.2 and release-notes.md on the release page.
# Each zip comes from the downloads branch and has to be exactly the checked one. Uses your own GitHub sign-in (gh).
$ErrorActionPreference = 'Stop'
$repo = 'codyrainy1/Engine-Hook-Enhanced'
$tag = 'v3.2-enhanced-1'
$sha = [ordered]@{
    AVX2 = '08aa5f0afb76ea8f710d8bf9be5ebaa5d5414ece4f2cf26257cfb7762b87223f'
    Zen3 = '5d06f4b7d6fdded54241a3bc87ab33f3d23ce184cb080fb0c5331a08223f9b13'
    Zen4 = 'e16dab27e16a3903ab8f7cd3531fc988b644a5486ae2fec5a5eb6ae7d2f63a63'
    Zen5 = 'cf50bef304ac8ad5019e2691f582a7e8186669758b49b0f87200e362e100051c'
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
