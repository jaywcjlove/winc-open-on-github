#!/bin/sh
set -eu

script_dir=$(CDPATH= cd -- "$(dirname "$0")" && pwd)
# shellcheck source=github.sh
. "$script_dir/github.sh"

file=${1:-}

require_github_repo

if [ -z "$file" ]; then
  open_url "https://github.com/$repo"
  exit 0
fi

root=$(git rev-parse --show-toplevel)

case $file in
  /*) abs=$file ;;
  *) abs=$PWD/$file ;;
esac

[ -e "$abs" ] || fail "The selected path does not exist."

if [ -d "$abs" ]; then
  dir=$abs
  kind=tree
else
  dir=$(dirname "$abs")
  kind=blob
fi

git -C "$dir" rev-parse --is-inside-work-tree >/dev/null 2>&1 || fail "This path is outside the Git repository."

file_root=$(git -C "$dir" rev-parse --show-toplevel)
[ "$file_root" = "$root" ] || fail "This path is outside the current project."

if [ -d "$abs" ]; then
  prefix=$(git -C "$abs" rev-parse --show-prefix)
  rel=${prefix%/}
else
  prefix=$(git -C "$dir" rev-parse --show-prefix)
  rel=${prefix}$(basename "$abs")
fi

ref=$(current_ref)
encoded_ref=$(urlencode "$ref")
encoded_path=$(urlencode "$rel")

if [ -n "$rel" ]; then
  page="https://github.com/$repo/$kind/$encoded_ref/$encoded_path"
else
  page="https://github.com/$repo"
fi

open_url "$page"
