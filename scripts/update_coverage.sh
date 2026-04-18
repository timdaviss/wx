#!/usr/bin/env bash
# Introspects the wx repo and updates coverage_spec.json.
# Run from the repo root: ./scripts/update_coverage.sh

set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

# --- Helpers ---

has_file() { [ -f "$1" ]; }

file_is_stub() {
    # Returns 0 if the file's run() function is ONLY a bail! stub.
    # A command is a stub if its run function body is just a bail!.
    local file="$1"
    if ! has_file "$file"; then return 0; fi
    # Extract the run function, check if it's just a bail
    local run_body
    run_body=$(sed -n '/^pub fn run/,/^}/p' "$file")
    local line_count
    line_count=$(echo "$run_body" | grep -v '^$' | wc -l | tr -d ' ')
    # A stub has ~3 lines: fn signature, bail!, closing brace
    [ "$line_count" -le 4 ] && echo "$run_body" | grep -q 'bail!'
}

count_tests_in() {
    # Count #[test] annotations in a file or directory
    local path="$1"
    local count=0
    if [ -d "$path" ]; then
        count=$(grep -r '#\[test\]' "$path" 2>/dev/null | wc -l | tr -d ' ')
    elif [ -f "$path" ]; then
        count=$(grep -c '#\[test\]' "$path" 2>/dev/null || true)
        count=$(echo "$count" | tr -d ' ')
    fi
    echo "${count:-0}"
}

# --- Commands ---

cmd_implemented() {
    local cmd="$1"
    local file="src/commands/${cmd}.rs"
    ! file_is_stub "$file" && echo "true" || echo "false"
}

cmd_has_tests() {
    local cmd="$1"
    local file="src/commands/${cmd}.rs"
    local count
    count=$(count_tests_in "$file")
    [ "$count" -gt 0 ] && echo "true" || echo "false"
}

# --- Formats ---

fmt_implemented() {
    local fmt="$1"
    local file="src/format/${fmt}.rs"
    ! file_is_stub "$file" && echo "true" || echo "false"
}

fmt_has_tests() {
    local fmt="$1"
    local file="src/format/${fmt}.rs"
    local count
    count=$(count_tests_in "$file")
    [ "$count" -gt 0 ] && echo "true" || echo "false"
}

# --- Options (heuristic: grep for relevant code patterns) ---

opt_implemented() {
    local opt="$1"
    case "$opt" in
        units_metric)
            # Metric is the default; implemented if current weather works
            echo "true" ;;
        units_imperial)
            grep -rq 'imperial\|fahrenheit\|Imperial' src/ 2>/dev/null && echo "true" || echo "false" ;;
        config_file)
            grep -rq 'config\.\(toml\|yaml\|json\)' src/ 2>/dev/null && echo "true" || echo "false" ;;
        caching)
            grep -rq 'cache\|Cache' src/ 2>/dev/null && echo "true" || echo "false" ;;
        shell_completions)
            grep -rq 'completions\|generate.*Shell' src/ 2>/dev/null && echo "true" || echo "false" ;;
        *)
            echo "false" ;;
    esac
}

opt_has_tests() {
    local opt="$1"
    case "$opt" in
        units_imperial)
            grep -rq '#\[test\].*\n.*imperial\|imperial.*#\[test\]' src/ tests/ 2>/dev/null && echo "true" || echo "false" ;;
        config_file)
            grep -rl 'config' tests/ 2>/dev/null | xargs grep -l '#\[test\]' 2>/dev/null && echo "true" || echo "false" ;;
        *)
            echo "false" ;;
    esac
}

# --- Build the JSON ---

COMMANDS=("now" "forecast" "history" "air" "marine")
FORMATS=("text" "json" "csv" "table")
OPTIONS=("units_metric" "units_imperial" "config_file" "caching" "shell_completions")

cmds_impl=0
cmds_total=${#COMMANDS[@]}
fmts_impl=0
fmts_total=${#FORMATS[@]}
opts_impl=0
opts_total=${#OPTIONS[@]}

json='{'

# Commands
json+='"commands":{'
for i in "${!COMMANDS[@]}"; do
    cmd="${COMMANDS[$i]}"
    impl=$(cmd_implemented "$cmd")
    tests=$(cmd_has_tests "$cmd")
    [ "$impl" = "true" ] && ((cmds_impl++)) || true
    json+="\"$cmd\":{\"implemented\":$impl,\"has_tests\":$tests}"
    [ "$i" -lt $((cmds_total - 1)) ] && json+=','
done
json+='},'

# Formats
json+='"formats":{'
for i in "${!FORMATS[@]}"; do
    fmt="${FORMATS[$i]}"
    impl=$(fmt_implemented "$fmt")
    tests=$(fmt_has_tests "$fmt")
    [ "$impl" = "true" ] && ((fmts_impl++)) || true
    json+="\"$fmt\":{\"implemented\":$impl,\"has_tests\":$tests}"
    [ "$i" -lt $((fmts_total - 1)) ] && json+=','
done
json+='},'

# Options
json+='"options":{'
for i in "${!OPTIONS[@]}"; do
    opt="${OPTIONS[$i]}"
    impl=$(opt_implemented "$opt")
    tests=$(opt_has_tests "$opt")
    [ "$impl" = "true" ] && ((opts_impl++)) || true
    json+="\"$opt\":{\"implemented\":$impl,\"has_tests\":$tests}"
    [ "$i" -lt $((opts_total - 1)) ] && json+=','
done
json+='},'

# Summary
json+='"summary":{'
json+="\"commands_implemented\":$cmds_impl,\"commands_total\":$cmds_total,"
json+="\"formats_implemented\":$fmts_impl,\"formats_total\":$fmts_total,"
json+="\"options_implemented\":$opts_impl,\"options_total\":$opts_total"
json+='}}'

echo "$json" | python3 -m json.tool > coverage_spec.json
echo "Updated coverage_spec.json"
cat coverage_spec.json
