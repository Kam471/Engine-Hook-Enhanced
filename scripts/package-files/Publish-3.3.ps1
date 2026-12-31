# Makes the release 3.3 on GitHub: the four checked zips of the folder release-3.3 and release-notes-3.3.md.
# The release of 3.2 is not touched. Uses your own GitHub sign-in (gh).
$ErrorActionPreference = 'Stop'
$repo = 'codyrainy1/Engine-Hook-Enhanced'
$tag = 'v3.3-enhanced-1'
$branch = 'main'
$sha = [ordered]@{
    AVX2 = '423906d8ea47359b50bc51fd966d935de7026ddd6b2fad959ac4eae9a7373c1c'
    Zen3 = 'a63656c05135437815e65daca751b2482519ce86f7306094fe82dc8bd9f3405f'
    Zen4 = '7487578db435a98b66a4de6563a0ef78221d00ca353dd477dd77fee62370fa95'
    Zen5 = '5d3304172a97f69058f8cc999988dda46db5fdce40de46202f81fd01273cf01c'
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
