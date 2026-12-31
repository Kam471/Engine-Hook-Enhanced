# Makes the release 3.3 on GitHub: the four checked zips of the folder release-3.3 and release-notes-3.3.md.
# The release of 3.2 is not touched. Uses your own GitHub sign-in (gh).
$ErrorActionPreference = 'Stop'
$repo = 'codyrainy1/Engine-Hook-Enhanced'
$tag = 'v3.3-enhanced-1'
$branch = 'main'
$sha = [ordered]@{
    AVX2 = 'be365914c43bbd19b9c8cfaf56ed7aff61be27c6623759bb9b8137b9cb142655'
    Zen3 = '533d0dfb92c594326d90d31080c022e7f834195b276707843404d60937843b5b'
    Zen4 = '66f2d213a46af866c2699abeb2e96bab372290e031b2b243879389603b1dfe06'
    Zen5 = '53ebdd0b8d9dd0d49674edc12738ffb8b777942e88a518a8ee6d0d0b3b65779e'
}
$notes = Join-Path $PSScriptRoot 'release-notes-3.3.md'
if (-not (Test-Path -LiteralPath $notes)) { throw 'release-notes-3.3.md is missing.' }
$files = foreach ($k in $sha.Keys) {
    $f = Join-Path $PSScriptRoot "..\release-3.3\Engine-Hook-Enhanced-$k.zip"
    if (-not (Test-Path -LiteralPath $f) -or (Get-FileHash -LiteralPath $f).Hash -ne $sha[$k]) { throw "$k is not the checked file. Nothing was put online." }
    (Resolve-Path -LiteralPath $f).Path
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
# (Again: a word on the error stream is no end. The answers are looked at one by one.)
$ErrorActionPreference = 'Continue'
& $gh api "repos/$repo/contents/scripts/package-files/Publish-3.3.ps1?ref=$branch" *> $null
if ($LASTEXITCODE -ne 0) { throw "The source of 3.3 is not on GitHub yet ($branch). Nothing was put online." }
& $gh release view $tag --repo $repo *> $null
if ($LASTEXITCODE -eq 0) {
    Write-Host 'Uploading to the release page of 3.3...'
    & $gh release upload $tag $files --clobber --repo $repo
    if ($LASTEXITCODE -ne 0) { throw 'The upload failed.' }
    & $gh release edit $tag --repo $repo --notes-file $notes
    if ($LASTEXITCODE -ne 0) { throw 'The files are up, but the text of the release was not changed.' }
} else {
    Write-Host 'Making the release page of 3.3 and uploading...'
    & $gh release create $tag $files --repo $repo --target $branch --prerelease --title 'Engine Hook Enhanced 3.3' --notes-file $notes
    if ($LASTEXITCODE -ne 0) { throw 'The release could not be made.' }
}
Write-Host "`nDone: https://github.com/$repo/releases/tag/$tag"
Start-Process "https://github.com/$repo/releases/tag/$tag"
