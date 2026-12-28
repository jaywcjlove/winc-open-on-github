param(
  [string]$File
)

$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [Text.Encoding]::UTF8

. (Join-Path $PSScriptRoot 'github.ps1')

Require-GitHubRepo

if (-not $File) {
  Open-Url ('https://github.com/' + $Repo)
  exit 0
}

$root = Invoke-Git rev-parse --show-toplevel
if (-not [IO.Path]::IsPathRooted($File)) {
  $File = Join-Path (Get-Location).ProviderPath $File
}

if (-not (Test-Path -LiteralPath $File)) {
  Fail 'The selected path does not exist.'
}

$item = Get-Item -LiteralPath $File -Force
if ($item.PSIsContainer) {
  $dir = $item.FullName
  $kind = 'tree'
} else {
  $dir = $item.DirectoryName
  $kind = 'blob'
}

Invoke-Git -C $dir rev-parse --is-inside-work-tree *> $null
if ($LASTEXITCODE) {
  Fail 'This path is outside the Git repository.'
}

$fileRoot = Invoke-Git -C $dir rev-parse --show-toplevel
if ($fileRoot -ne $root) {
  Fail 'This path is outside the current project.'
}

if ($item.PSIsContainer) {
  $rel = (Invoke-Git -C $item.FullName rev-parse --show-prefix).TrimEnd('/')
} else {
  $prefix = Invoke-Git -C $dir rev-parse --show-prefix
  $rel = $prefix + $item.Name
}

if (-not $rel) {
  Open-Url ('https://github.com/' + $Repo)
  exit 0
}

$ref = Get-CurrentRef
$encodedRef = [Uri]::EscapeDataString($ref) -replace '%2F', '/'
$encodedPath = (($rel -split '/') | ForEach-Object { [Uri]::EscapeDataString($_) }) -join '/'
Open-Url ('https://github.com/' + $Repo + '/' + $kind + '/' + $encodedRef + '/' + $encodedPath)
