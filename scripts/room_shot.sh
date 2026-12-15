#!/usr/bin/env bash
# Takes a picture of whole rooms, as the game draws them, without opening a
# window: the fastest way to see what a room's YAML looks like.
#
#   scripts/room_shot.sh 3             room 3 -> target/room-shots/room_003.png
#   scripts/room_shot.sh --grid 3 4    rooms 3 and 4, ruled in H (..._grid.png)
#   scripts/room_shot.sh --chapter 2 3 room 3 in Chapter 2 (room_003_ch2.png)
#   scripts/room_shot.sh --moments 8 3 room 3 played on from its first frame, a
#                                      picture every 0.1 s (..._01.png, ...);
#                                      --moments 8:0.5 takes one every 0.5 s
#   scripts/room_shot.sh --hero 12,4 3 the game's own view, the hero's feet there
#   scripts/room_shot.sh --bloom 0.5 --chapter 8 3
#                                      a Bloom room woken first, as far as half
#                                      the clear spreads from the hero
#                                      (..._bloom050.png); --bloom 1 all of it
#   scripts/room_shot.sh               every room, the chapters' boss rooms too
#
# Prints the path of each picture, one per line, and nothing else.
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repo_root"

usage="usage: $0 [--grid] [--chapter N] [--moments N[:S]] [--hero X,Y] [--bloom S] [room ID...]"
extra=()
chapter=1
rooms=()
while [ $# -gt 0 ]; do
    case "$1" in
        --grid) extra+=(--grid) ;;
        --moments | --hero | --bloom)
            [ $# -gt 1 ] || { echo "$usage" >&2; exit 2; }
            extra+=("$1" "$2")
            shift
            ;;
        --chapter)
            shift
            case "${1:-}" in
                *[!0-9]* | "") echo "$usage" >&2; exit 2 ;;
                *) chapter="$1" ;;
            esac
            ;;
        *[!0-9]* | "") echo "$usage" >&2; exit 2 ;;
        *) rooms+=("$1") ;;
    esac
    shift
done
if [ ${#rooms[@]} -eq 0 ]; then
    for file in src/assets/rooms/room_*.yaml; do
        id="${file##*room_}"
        rooms+=("$((10#${id%.yaml}))")
    done
    # A chapter's boss room is room 900 + its number.
    for file in src/assets/chapters/chapter_*_boss.yaml; do
        id="${file##*chapter_}"
        rooms+=("$((900 + 10#${id%_boss.yaml}))")
    done
fi

cargo build --quiet --locked --bin afterward

log="$(mktemp)"
trap 'rm -f "$log"' EXIT
for room in "${rooms[@]}"; do
    # The game's own log is only worth reading when the picture failed.
    if ! cargo run --quiet --locked --bin afterward -- --room "$room" --chapter "$chapter" --shot ${extra[@]+"${extra[@]}"} 2>"$log"; then
        cat "$log" >&2
        exit 1
    fi
done
