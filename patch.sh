#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
set -eu
cat niri.patch
for source in src/cat.rs src/cat/art.rs src/cat/kitten.png; do
    git diff --binary --no-index --no-color -- /dev/null "$source" || test "$?" -eq 1
done
