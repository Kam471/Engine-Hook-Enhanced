# Makes the release 3.4 on GitHub: the four checked zips of the folder release-3.3 and release-notes-3.4.md.
# The release of 3.2 is not touched. Uses your own GitHub sign-in (gh).
$ErrorActionPreference = 'Stop'
$repo = 'codyrainy1/Engine-Hook-Enhanced'
$tag = 'v3.4-enhanced-1'
$branch = 'main'
$sha = [ordered]@{
    AVX2 = '03a520c0e6f8d2e0ea66d80638890c9d753a09471bf7ec09194fbbac4b31fda4'
    Zen3 = '480319c62ac9fcdc6c086656ff69f008346e73793ff29f9de6744ba69c59e229'
    Zen4 = 'a3641647a767f866a7ee0a164ecd68a66ea53b1f49d15ece7e27059f1dedf123'
    Zen5 = '0256287274806bfed9b5f3a88b8a4fb27969f6af903794d729baeb3de4053bff'
}
$notes = Join-Path $PSScriptRoot 'release-notes-3.4.md'
if (-not (Test-Path -LiteralPath $notes)) { throw 'release-notes-3.4.md is missing.' }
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
& $gh api "repos/$repo/contents/scripts/package-files/Publish-3.4.ps1?ref=$branch" *> $null
if ($LASTEXITCODE -ne 0) { throw "The source of 3.4 is not on GitHub yet ($branch). Nothing was put online." }
& $gh release view $tag --repo $repo *> $null
if ($LASTEXITCODE -eq 0) {
    Write-Host 'Uploading to the release page of 3.4...'
    & $gh release upload $tag $files --clobber --repo $repo
    if ($LASTEXITCODE -ne 0) { throw 'The upload failed.' }
    & $gh release edit $tag --repo $repo --notes-file $notes
    if ($LASTEXITCODE -ne 0) { throw 'The files are up, but the text of the release was not changed.' }
} else {
    Write-Host 'Making the release page of 3.4 and uploading...'
    & $gh release create $tag $files --repo $repo --target $branch --prerelease --title 'Engine Hook Enhanced 3.4' --notes-file $notes
    if ($LASTEXITCODE -ne 0) { throw 'The release could not be made.' }
}
Write-Host "`nDone: https://github.com/$repo/releases/tag/$tag"
Start-Process "https://github.com/$repo/releases/tag/$tag"
