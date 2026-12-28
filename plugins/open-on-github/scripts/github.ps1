function Fail([string]$Message) {
  [Console]::Error.WriteLine($Message)
  exit 1
}

function Invoke-Git {
  param(
    [Parameter(ValueFromRemainingArguments = $true)]
    [string[]]$GitArgs
  )

  # Windows PowerShell 5.1 turns native stderr into a terminating error when
  # $ErrorActionPreference is Stop. Keep Git lookups running so a missing
  # origin can fall through to the other remotes.
  $prev = $ErrorActionPreference
  $ErrorActionPreference = 'Continue'
  try {
    & git @GitArgs 2>$null
  } finally {
    $ErrorActionPreference = $prev
  }
}

function Get-GitHubRepo([string]$Url) {
  if ($Url -match '^([a-z][a-z0-9+.-]*://)?([^@/]+@)?(www\.|ssh\.)?github\.com(:[0-9]+)?[:/]([^/]+/[^/]+?)(\.git)?/*$') {
    return $Matches[5]
  }
  return $null
}

function Get-GitHubRemoteUrl {
  $remotes = @(Invoke-Git remote | Where-Object { $_ })

  if ($remotes -contains 'origin') {
    $origin = Invoke-Git remote get-url origin
    if ($origin) {
      return $origin
    }
  }

  foreach ($name in $remotes) {
    if ($name -eq 'origin') {
      continue
    }
    $url = Invoke-Git remote get-url $name
    if (Get-GitHubRepo $url) {
      return $url
    }
  }

  return $null
}

function Require-GitHubRepo {
  Invoke-Git rev-parse --is-inside-work-tree *> $null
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
  $branch = Invoke-Git symbolic-ref --short -q HEAD
  if ($branch) {
    return $branch
  }

  $sha = Invoke-Git rev-parse -q --verify HEAD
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
