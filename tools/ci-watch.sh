#!/usr/bin/env bash
# Follows one GitHub Actions run of Variably-Constant/Wgpu: prints a line
# for each job as it completes, with its conclusion, and a last line
# `RUN completed <conclusion>` when the run ends, then exits. A gh call
# that fails prints a line saying so and the watch carries on; a run that
# stays queued or in progress prints a line every ten minutes.
#
#   bash tools/ci-watch.sh <run id>
set -u
run="$1"
repo="${WGPU_CI_REPO:-Variably-Constant/Wgpu}"
prev=""
polls=0
while true; do
    if ! cur=$(gh run view "$run" --repo "$repo" --json jobs --jq '.jobs[] | select(.status == "completed") | "\(.name): \(.conclusion // "none")"' 2>&1); then
        echo "gh failed: $(printf '%s' "$cur" | head -n 1)"
        sleep 60
        continue
    fi
    cur=$(printf '%s\n' "$cur" | tr -d '\r' | sort)
    comm -13 <(printf '%s\n' "$prev") <(printf '%s\n' "$cur") | grep -v '^$'
    prev="$cur"
    state=$(gh run view "$run" --repo "$repo" --json status,conclusion --jq '"\(.status) \(.conclusion // "")"' 2>&1 | tr -d '\r')
    case "$state" in
        completed*) echo "RUN $state"; exit 0 ;;
    esac
    polls=$((polls + 1))
    if [ $((polls % 10)) -eq 0 ]; then echo "still $state after $polls polls"; fi
    sleep 60
done
