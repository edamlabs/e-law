#!/usr/bin/env bash
NAME=no-embedded-catalogue
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

whl=$(wheel)
venv_with "$WORK/venv" "$whl"
fixture "$WORK/project" eager
rm -rf "$WORK/project/.law"

err=$(cd "$WORK/project" && env -i PATH="$WORK/venv/bin:$SCRUBBED" "$WORK/venv/bin/law" check 2>&1 >/dev/null) && code=0 || code=$?
[[ $code -eq 2 ]] || die "a project that tracks no catalog ran: exit $code"
[[ $err == *".law/catalog/eager/"* ]] || die "the fault does not name where the catalog is expected: $err"
ok "$NAME"
