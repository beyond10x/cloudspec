#!/bin/sh
# The wall time of the gate's steps. No build.
#   step-time.sh <step> <command>...  run the command, then print "step <step>: <seconds> s" (with
#                                     its exit status when it failed); exits with its status.
#   step-time.sh --start <step>       note the start of a step that runs between this call and
#   step-time.sh --end <step>         this one, and print its line (the gate's own steps, so that
#                                     no step starts another task process).
# Each line is also appended to target/check-steps.txt (CHECK_STEPS), the list `task check` prints
# at its end.
set -u

list=${CHECK_STEPS:-target/check-steps.txt}
mark="$list.start"

usage() {
  echo "usage: step-time.sh <step> <command>... | --start <step> | --end <step>" >&2
  exit 2
}

line() {
  awk -v a="$1" -v b="$2" -v s="$3" -v c="$4" 'BEGIN {
    printf "step %s: %.1f s", s, (b - a) / 1e9
    if (c != 0) printf " (exit %d)", c
    printf "\n"
  }' | tee -a "$list"
}

[ "$#" -ge 2 ] || usage
mkdir -p "$(dirname "$list")"
case $1 in
  --start)
    [ "$#" -eq 2 ] || usage
    printf '%s %s\n' "$2" "$(date +%s%N)" > "$mark"
    ;;
  --end)
    [ "$#" -eq 2 ] || usage
    read -r step start < "$mark" || { echo "step-time.sh: no step started" >&2; exit 2; }
    if [ "$step" != "$2" ]; then
      echo "step-time.sh: --end $2, but the step started is $step" >&2
      exit 2
    fi
    rm -f "$mark"
    line "$start" "$(date +%s%N)" "$2" 0
    ;;
  *)
    step=$1
    shift
    start=$(date +%s%N)
    status=0
    "$@" || status=$?
    line "$start" "$(date +%s%N)" "$step" "$status"
    exit "$status"
    ;;
esac
