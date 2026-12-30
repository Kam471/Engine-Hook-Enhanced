# Puts the four checked zips of update 3.1 and release-notes.md on the release page.
# Each zip comes from the downloads branch and has to be exactly the checked one. Uses your own GitHub sign-in (gh).
$ErrorActionPreference = 'Stop'
$repo = 'codyrainy1/Engine-Hook-Enhanced'
$tag = 'v3.2-enhanced-1'
$sha = [ordered]@{
    AVX2 = '91d5d4dc5607069c8b8f5e7643b293be7cc089eccfe32f1c3db00a1c653eadff'
    Zen3 = 'e21f75e659243cfa711d53b2cba61aedc6f7f3e8da9477ea916787f44f4b916a'
    Zen4 = '85f65916f26e9d9959e1601d2c0ec12b80db4b84fff56750a145e2bcd383b2e9'
    Zen5 = '5af2d77bd85ff2075afd9f4bbf05401c994dfdb32ffa2cb81949850efb28bb44'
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
