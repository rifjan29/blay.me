#!/usr/bin/env bash
# Linux performance sampler for blay.me (AC-PERF-01..08).
#
# Samples an already-running blay.me process from /proc (no network, no root,
# no changes to the app). Intended for manual Phase 6 benchmarks:
#   - widget-only / tray-only idle RSS + average CPU (10 minutes)
#   - Relax audio RSS stability (30 minutes)
#   - ongoing soak checks (72 hours)
#
# Usage:
#   tests/benchmarks/measure-linux.sh --mode widget-only --duration 600
#   tests/benchmarks/measure-linux.sh --pid 12345 --mode tray-only --duration 600
#   tests/benchmarks/measure-linux.sh --mode relax-audio --duration 1800 --out /tmp/blay-relax.md
#
# Notes:
#   - The app must already be running and visible/hidden in the requested mode.
#   - "Startup p95" (10 runs) and "dashboard first open" are measured separately
#     with timestamps around launching the app / clicking the tray item; this
#     script only samples a running process.
#   - DB transaction count (AC-PERF-06) is not derived here; use the app's
#     runtime instrumentation/logs. This script reports process write_bytes and
#     live DB/WAL size as supporting evidence.

set -euo pipefail

usage() {
  sed -n '2,24p' "$0" | sed 's/^# \{0,1\}//'
}

PROCESS_NAME=""
PID=""
MODE="unspecified"
DURATION=600
INTERVAL=5
OUT=""

while [[ $# -gt 0 ]]; do
  case "$1" in
    --pid)
      [[ $# -ge 2 ]] || { echo "error: --pid requires a value" >&2; exit 2; }
      PID="$2"; shift 2 ;;
    --process)
      [[ $# -ge 2 ]] || { echo "error: --process requires a value" >&2; exit 2; }
      PROCESS_NAME="$2"; shift 2 ;;
    --mode)
      [[ $# -ge 2 ]] || { echo "error: --mode requires a value" >&2; exit 2; }
      MODE="$2"; shift 2 ;;
    --duration)
      [[ $# -ge 2 ]] || { echo "error: --duration requires a value" >&2; exit 2; }
      DURATION="$2"; shift 2 ;;
    --interval)
      [[ $# -ge 2 ]] || { echo "error: --interval requires a value" >&2; exit 2; }
      INTERVAL="$2"; shift 2 ;;
    --out)
      [[ $# -ge 2 ]] || { echo "error: --out requires a value" >&2; exit 2; }
      OUT="$2"; shift 2 ;;
    -h|--help)
      usage; exit 0 ;;
    *)
      echo "error: unknown argument: $1" >&2; usage >&2; exit 2 ;;
  esac
done

[[ "$PID" =~ ^[0-9]+$ || -z "$PID" ]] || { echo "error: --pid must be numeric" >&2; exit 2; }
[[ "$DURATION" =~ ^[0-9]+$ && "$DURATION" -gt 0 ]] || { echo "error: --duration must be a positive integer (seconds)" >&2; exit 2; }
[[ "$INTERVAL" =~ ^[0-9]+$ && "$INTERVAL" -gt 0 ]] || { echo "error: --interval must be a positive integer (seconds)" >&2; exit 2; }
if [[ "$INTERVAL" -gt "$DURATION" ]]; then
  INTERVAL="$DURATION"
fi

if [[ -z "$PID" ]]; then
  if [[ -n "$PROCESS_NAME" ]]; then
    PID="$(pgrep -n -x "$PROCESS_NAME" 2>/dev/null || true)"
  else
    for candidate in blay-desktop blay.me blay-me; do
      PID="$(pgrep -n -x "$candidate" 2>/dev/null || true)"
      [[ -n "$PID" ]] && break
    done
  fi
fi

if [[ -z "$PID" ]]; then
  echo "error: blay.me process not found. Start the app, then pass --pid <pid> or --process <name>." >&2
  exit 1
fi
if [[ ! -r "/proc/$PID/stat" ]]; then
  echo "error: cannot read /proc/$PID (process not running or permission denied)." >&2
  exit 1
fi

CLK_TCK="$(getconf CLK_TCK)"
DATA_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/me.blay.desktop"
TMP="$(mktemp "${TMPDIR:-/tmp}/blay-bench.XXXXXX")"
trap 'rm -f "$TMP"' EXIT

rss_kb() { awk '/^VmRSS:/ {print $2; found=1} END {if (!found) print 0}' "/proc/$PID/status" 2>/dev/null || echo 0; }
threads() { awk '/^Threads:/ {print $2; found=1} END {if (!found) print 0}' "/proc/$PID/status" 2>/dev/null || echo 0; }
cpu_ticks() {
  local rest
  rest="$(sed 's/^.*) //' "/proc/$PID/stat" 2>/dev/null || echo "")"
  awk '{print ($12 + $13)}' <<<"$rest"
}
write_bytes() { awk '/^write_bytes:/ {print $2; found=1} END {if (!found) print 0}' "/proc/$PID/io" 2>/dev/null || echo 0; }
fd_count() { find "/proc/$PID/fd" -mindepth 1 -maxdepth 1 2>/dev/null | wc -l | tr -d ' '; }
db_bytes() {
  {
    stat -c '%s' "$DATA_DIR/blay.db" 2>/dev/null || echo 0
    stat -c '%s' "$DATA_DIR/blay.db-wal" 2>/dev/null || echo 0
    stat -c '%s' "$DATA_DIR/blay.db-shm" 2>/dev/null || echo 0
  } | awk '{s+=$1} END {print s+0}'
}
backup_bytes() {
  if [[ ! -d "$DATA_DIR/backups" ]]; then
    echo 0
    return 0
  fi
  (find "$DATA_DIR/backups" -maxdepth 1 -type f -name 'blay-backup-*.db' -printf '%s\n' 2>/dev/null || true) \
    | awk '{s+=$1} END {print s+0}'
}
timestamp() { date +%s.%N; }

START_TS="$(timestamp)"
START_SAMPLE="$(rss_kb) $(threads) $(cpu_ticks) $(write_bytes) $(db_bytes) $(fd_count)"
read -r START_RSS START_THREADS START_TICKS START_WRITE START_DB START_FDS <<<"$START_SAMPLE"
PEAK_RSS="$START_RSS"
PEAK_THREADS="$START_THREADS"
PEAK_FDS="$START_FDS"
SAMPLE_COUNT=0

printf 'timestamp\telapsed_s\trss_kb\tthreads\tcpu_ticks\twrite_bytes\tdb_bytes\tfds\n' >>"$TMP"
printf '%s\t0\t%s\t%s\t%s\t%s\t%s\t%s\n' \
  "$START_TS" "$START_RSS" "$START_THREADS" "$START_TICKS" "$START_WRITE" "$START_DB" "$START_FDS" >>"$TMP"
SAMPLE_COUNT=$((SAMPLE_COUNT + 1))

while true; do
  if ! kill -0 "$PID" 2>/dev/null || [[ ! -r "/proc/$PID/stat" ]]; then
    echo "error: process $PID exited before the sampling window completed." >&2
    exit 1
  fi
  NOW_TS="$(timestamp)"
  ELAPSED="$(awk -v a="$START_TS" -v b="$NOW_TS" 'BEGIN {printf "%.3f", b - a}')"
  if awk -v e="$ELAPSED" -v d="$DURATION" 'BEGIN {exit !(e >= d)}'; then
    break
  fi
  REMAIN="$(awk -v d="$DURATION" -v e="$ELAPSED" -v i="$INTERVAL" 'BEGIN {r=d-e; if (r > i) r=i; printf "%.3f", r}')"
  sleep "$REMAIN"

  RSS="$(rss_kb)"
  THREADS="$(threads)"
  TICKS="$(cpu_ticks)"
  WRITE="$(write_bytes)"
  DB="$(db_bytes)"
  FDS="$(fd_count)"
  NOW_TS="$(timestamp)"
  ELAPSED="$(awk -v a="$START_TS" -v b="$NOW_TS" 'BEGIN {printf "%.3f", b - a}')"

  printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' \
    "$NOW_TS" "$ELAPSED" "$RSS" "$THREADS" "$TICKS" "$WRITE" "$DB" "$FDS" >>"$TMP"
  SAMPLE_COUNT=$((SAMPLE_COUNT + 1))

  [[ "$RSS" -gt "$PEAK_RSS" ]] && PEAK_RSS="$RSS"
  [[ "$THREADS" -gt "$PEAK_THREADS" ]] && PEAK_THREADS="$THREADS"
  [[ "$FDS" -gt "$PEAK_FDS" ]] && PEAK_FDS="$FDS"
done

END_TS="$(timestamp)"
END_RSS="$(rss_kb)"
END_THREADS="$(threads)"
END_TICKS="$(cpu_ticks)"
END_WRITE="$(write_bytes)"
END_DB="$(db_bytes)"
END_FDS="$(fd_count)"
BACKUP_TOTAL="$(backup_bytes)"
ELAPSED_TOTAL="$(awk -v a="$START_TS" -v b="$END_TS" 'BEGIN {printf "%.3f", b - a}')"

read -r AVG_RSS_KIB <<<"$(awk -F'\t' 'NR>1 {s+=$3; n++} END {if (n) printf "%.0f", s/n; else print 0}' "$TMP")"
read -r CPU_AVG TICKS_DELTA <<<"$(awk -v start="$START_TICKS" -v end="$END_TICKS" -v hz="$CLK_TCK" -v secs="$ELAPSED_TOTAL" \
  'BEGIN {d=end-start; if (d<0) d=0; cpu=(secs>0)?(d/hz/secs*100):0; printf "%.3f %.0f", cpu, d}')"
read -r WRITE_DELTA BYTES_PER_SEC <<<"$(awk -v s="$START_WRITE" -v e="$END_WRITE" -v secs="$ELAPSED_TOTAL" \
  'BEGIN {d=e-s; if (d<0) d=0; printf "%.0f %.1f", d, (secs>0)?d/secs:0}')"
DB_DELTA="$((END_DB - START_DB))"

{
  echo "# blay.me Linux benchmark sample"
  echo
  echo "- Generated: $(date -u '+%Y-%m-%dT%H:%M:%SZ')"
  echo "- Mode: \`$MODE\`"
  echo "- PID: \`$PID\` (\`$(tr -d '\0' <"/proc/$PID/comm" 2>/dev/null || echo unknown)\`)"
  echo "- Duration requested/observed: ${DURATION}s / ${ELAPSED_TOTAL}s (${SAMPLE_COUNT} samples, ~${INTERVAL}s)"
  echo "- Kernel: $(uname -sr)"
  echo "- Data directory: \`$DATA_DIR\`"
  echo "- Clock ticks/sec: $CLK_TCK"
  echo
  echo "| Metric | Value |"
  echo "|---|---:|"
  awk -v kib="$AVG_RSS_KIB" 'BEGIN {printf "| Average RSS | %.1f MiB (%d KiB) |\n", kib/1024, kib}'
  awk -v kib="$PEAK_RSS" 'BEGIN {printf "| Peak RSS | %.1f MiB (%d KiB) |\n", kib/1024, kib}'
  awk -v kib="$START_RSS" -v end="$END_RSS" 'BEGIN {printf "| Start → End RSS | %.1f → %.1f MiB |\n", kib/1024, end/1024}'
  echo "| Average CPU | ${CPU_AVG}% (${TICKS_DELTA} ticks) |"
  echo "| Peak threads | ${PEAK_THREADS} (end ${END_THREADS}) |"
  echo "| Peak open FDs | ${PEAK_FDS} (end ${END_FDS}) |"
  echo "| Process write_bytes | ${WRITE_DELTA} bytes (${BYTES_PER_SEC} B/s; includes logs/DB) |"
  echo "| Live DB+WAL+SHM start → end | ${START_DB} → ${END_DB} bytes (Δ ${DB_DELTA}) |"
  echo "| Managed backups total | ${BACKUP_TOTAL} bytes |"
  echo
  echo "## Raw samples"
  echo
  echo '```tsv'
  cat "$TMP"
  echo '```'
  echo
  echo "Notes:"
  echo "- RSS threshold gates (AC-PERF-01/02): widget-only ≤ 100 MB, tray-only ≤ 80 MB (waiver required above target)."
  echo "- CPU idle gate (AC-PERF-03): ≤ 1.0% average, target ≤ 0.3%; note any sustained >3% spike in the manual checklist."
  echo "- \`write_bytes\` is process I/O written, not SQLite transaction count; record AC-PERF-06 separately from runtime instrumentation/logs."
  echo "- This sample is evidence only, not a substitute for the full 10-minute/24-hour/72-hour runs in the checklist."
} | if [[ -n "$OUT" ]]; then tee "$OUT"; else cat; fi
