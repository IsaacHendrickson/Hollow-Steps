#!/usr/bin/env sh
# Renders the fixed set of screenshots: every screen, a room per terrain preset and a room per
# enemy and boss. Usage: tools/shots.sh [folder]   (default: shots/, which git ignores)
# Uses xvfb-run on Linux when there is no display. The list names shipped rooms: if a room's
# enemy, preset or layout changes, change its line here.
set -eu
cd "$(dirname "$0")/.."
out=${1:-shots}

cargo build --quiet
game=${CARGO_TARGET_DIR:-target}/debug/hollow-steps

display=
if [ "$(uname)" = Linux ] && [ -z "${DISPLAY:-}" ] && [ -z "${WAYLAND_DISPLAY:-}" ]; then
    command -v xvfb-run >/dev/null || { echo "no display, and xvfb-run is not installed" >&2; exit 1; }
    display="xvfb-run -a"
fi

# shot <name> <what> [options...]
shot() {
    name=$1
    what=$2
    shift 2
    echo "$out/$name.png"
    # `$display` is left unquoted so it is two words, or none.
    $display "$game" --shot "$what" "$out/$name.png" "$@"
}

for screen in title pause settings confirm shop inventory map charms result; do
    shot "screen_$screen" "$screen"
done

shot terrain_stone room_118
shot terrain_mossy room_109
shot terrain_cave room_112
shot terrain_ruins room_110

# No shipped room places the `scout` enemy, so it has no shot.
shot enemy_chase room_102
shot enemy_scittish first
shot enemy_patrol room_101
shot enemy_swooper room_122 --at 800,1056
shot enemy_brute room_123 --tier 1
shot enemy_spitters room_124 --at 1060,516

shot boss_ash_warden boss
shot boss_cinder_hound room_121 --tier 1 --at 360,516
