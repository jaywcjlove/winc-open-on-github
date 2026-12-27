function Fail([string]$Message) {
  [Console]::Error.WriteLine($Message)
  exit 1
}

function Get-GitHubRepo([string]$Url) {
  if ($Url -match '^([a-z][a-z0-9+.-]*://)?([^@/]+@)?(www\.|ssh\.)?github\.com(:[0-9]+)?[:/]([^/]+/[^/]+?)(\.git)?/*$') {
    return $Matches[5]
  }
  return $null
}

function Get-GitHubRemoteUrl {
  $origin = git remote get-url origin 2>$null
  if ($origin) {
    return $origin
  }

  foreach ($name in @(git remote)) {
    $url = git remote get-url $name
    if (Get-GitHubRepo $url) {
      return $url
    }
  }

  return $null
}

function Require-GitHubRepo {
  git rev-parse --is-inside-work-tree *> $null
  if ($LASTEXITCODE) {
    Fail 'This folder is not a Git repository.'
  }

  $script:RemoteUrl = Get-GitHubRemoteUrl
  if (-not $script:RemoteUrl) {
    Fail 'This repository has no GitHub remote.'
  }

  $script:Repo = Get-GitHubRepo $script:RemoteUrl
  if (-not $script:Repo) {
    Fail 'The remote is not a github.com repository.'
  }
}

function Get-CurrentRef {
  $branch = git symbolic-ref --short -q HEAD
  if ($branch) {
    return $branch
  }

  $sha = git rev-parse -q --verify HEAD
  if (-not $sha) {
    Fail 'This repository has no commits yet.'
  }
  return $sha
}

function Open-Url([string]$Target) {
  if ($env:OPEN_ON_GITHUB_PRINT_ONLY) {
    [Console]::Out.WriteLine($Target)
    return
  }
  Start-Process $Target
}
