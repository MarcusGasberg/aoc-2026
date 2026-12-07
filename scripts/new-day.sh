#!/usr/bin/env bash
# Scaffold a new puzzle day.
#   scripts/new-day.sh 5
set -euo pipefail

day="${1:?usage: scripts/new-day.sh <day 1-25>}"
if ! [[ "$day" =~ ^([0-9]|1[0-9]|2[0-5])$ ]]; then
    echo "error: day must be 1-25 (got '$day')" >&2
    exit 1
fi

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
day_num=$((10#$day))
dd="$(printf '%02d' "$day_num")"
module="day$dd"
target="$root/src/days/$module.rs"

if [[ -e "$target" ]]; then
    echo "error: $target already exists" >&2
    exit 1
fi

sed "s/dayNN/$module/g" "$root/src/days/template.rs" > "$target"
sed -i "/^pub mod parse;/i pub mod $module;" "$root/src/days/mod.rs"
perl -0pi -e "s/    \}\]/    },\n        Day {\n            day: $day_num,\n            part1: $module::part1,\n            part2: $module::part2,\n        },\n    ]/" "$root/src/days/mod.rs"

touch "$root/inputs/$module.txt"
[[ -e "$root/inputs/$module.example.txt" ]] || touch "$root/inputs/$module.example.txt"

(cd "$root" && cargo fmt --quiet 2>/dev/null) || true

echo "created src/days/$module.rs"
echo "next: paste the puzzle input into inputs/$module.txt, then run \`cargo run -- $day_num\`"
