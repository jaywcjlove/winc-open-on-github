# Shared helpers for Open On GitHub. Sourced by the command scripts.

fail() {
  printf '%s\n' "$1" >&2
  exit 1
}

github_repo() {
  printf '%s\n' "$1" | sed -E -n \
    -e 's#/+$##' \
    -e 's#\.git$##' \
    -e 's#^([a-z][a-z0-9+.-]*://)?([^@/]+@)?(www\.|ssh\.)?github\.com(:[0-9]+)?[:/]([^/]+/[^/]+)$#\5#p'
}

github_remote_url() {
  if git remote get-url origin >/dev/null 2>&1; then
    git remote get-url origin
    return 0
  fi

  for name in $(git remote); do
    url=$(git remote get-url "$name")
    repo=$(github_repo "$url")
    if [ -n "$repo" ]; then
      printf '%s\n' "$url"
      return 0
    fi
  done

  return 1
}

require_github_repo() {
  git rev-parse --is-inside-work-tree >/dev/null 2>&1 || fail "This folder is not a Git repository."

  url=$(github_remote_url) || fail "This repository has no GitHub remote."
  repo=$(github_repo "$url")
  [ -n "$repo" ] || fail "The remote is not a github.com repository."
}

urlencode() {
  printf '%s\n' "$1" | LC_ALL=C awk '
    BEGIN {
      for (i = 1; i < 256; i++) ord[sprintf("%c", i)] = i
    }
    {
      s = ""
      for (i = 1; i <= length($0); i++) {
        c = substr($0, i, 1)
        s = s (c ~ /[A-Za-z0-9._~\/-]/ ? c : sprintf("%%%02X", ord[c]))
      }
      printf "%s", s
    }
  '
}

current_ref() {
  if git symbolic-ref --short -q HEAD >/dev/null 2>&1; then
    git symbolic-ref --short -q HEAD
  else
    git rev-parse -q --verify HEAD || fail "This repository has no commits yet."
  fi
}

open_url() {
  target=$1
  if [ -n "${OPEN_ON_GITHUB_PRINT_ONLY:-}" ]; then
    printf '%s\n' "$target"
    return 0
  fi

  case $(uname -s) in
    Darwin) open "$target" ;;
    *) xdg-open "$target" >/dev/null ;;
  esac
}
