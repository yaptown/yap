#!/usr/bin/env bash
# Lets cargo reuse a target/ directory from an earlier CI run.
#
# Cargo decides what to rebuild by comparing modification times, and a fresh
# checkout makes every file look new. So `save` records the contents target/
# was built from, and `restore` gives the files that still have them an old
# modification time.
#
# The record is absent while a job runs: if it fails partway, target/ matches
# no single commit, and the next run has to treat every file as new.
set -euo pipefail

record=target/.built-from
contents() { git -c core.quotePath=false ls-files --stage | LC_ALL=C sort; }

case $1 in
  restore)
    [ -f "$record" ] || { echo "No earlier build to reuse"; exit; }
    contents | LC_ALL=C comm -12 - "$record" | cut -f2 | tr '\n' '\0' |
      xargs -0 -r touch -c -h -t 200001010000
    echo "Changed since the cached build:"
    contents | LC_ALL=C comm -23 - "$record" | cut -f2 | sed -n 1,50p
    rm "$record"
    ;;
  save) contents > "$record" ;;
esac
