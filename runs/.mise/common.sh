# Shared by the tasks of runs/: source it, do not run it.

shopt -s nullglob

runs="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
repo="$(dirname "$runs")"
effort=xhigh
# The nono profiles claude-gen0-profile.json and claude-genN-profile.json hide the
# files outside the run. Two inputs of a run are not files: the MCP servers
# (--strict-mcp-config) and the auto memory.
settings='{"autoMemoryEnabled":false}'

# Prints the folder of the runs of the model $2 in the generation $1.
model_dir() {
  echo "$runs/$1/${2#claude-}-$effort"
}

# Prints the next free run number in the model folder $1.
next_run() {
  local n=0 d m
  for d in "$1"/run*/; do
    m="${d%/}"
    m="${m##*/run}"
    case "$m" in *[!0-9]* | '') continue ;; esac
    if [ "$m" -ge "$n" ]; then n=$((m + 1)); fi
  done
  echo "$n"
}

# Copies the rule of the skill patterned into the run folder $1. Always a copy:
# a linked rule does not load.
copy_rule() {
  mkdir -p "$1/.claude/rules"
  cp "$repo/.claude/rules/patterned.md" "$1/.claude/rules/"
}

# The flags of each claude run.
claude_flags=(--effort "$effort" --settings "$settings" --strict-mcp-config --permission-mode auto)

# Runs the command $3... in the run folder $1, in the sandbox of the nono profile
# $2. The run gets the folder run<M>.sandbox/ next to it for CARGO_HOME and
# TMPDIR, and the domains in domains.txt of its generation.
in_sandbox() {
  local dir="$1" profile="$2" cargo domain d
  local list="${1%/*/*}/domains.txt" domains=()
  shift 2
  # The rustup proxies in place of the mise shims, which fail in the sandbox;
  # RUSTUP_TOOLCHAIN of mise still applies.
  cargo="$(mise which cargo)" || return 1
  [ "$(cd "$dir" && pwd -P)" = "$dir" ] || { echo "not a real folder: $dir" >&2; return 1; }
  for d in "$list" "$dir.sandbox"; do
    if [ -L "$d" ]; then echo "a link: $d" >&2; return 1; fi
  done
  if [ -f "$list" ]; then
    while read -r domain; do
      if [ -n "$domain" ]; then domains+=(--allow-domain "$domain"); fi
    done < "$list"
  fi
  mkdir -p "$dir.sandbox/cargo" "$dir.sandbox/tmp"
  (
    cd "$dir" || exit 1
    PATH="$(dirname "$cargo"):$PATH" \
      nono run --profile "$profile" ${domains[@]+"${domains[@]}"} -- "$@"
  )
}

# A prefix that runs a command in a session of its own, without a terminal: a
# group that runs in the background of a terminal stops when it touches the
# terminal, and claude does. After `"${detached[@]}" <command> &`, $! is the id
# of the process and of its process group.
detached=(perl -MPOSIX -e 'POSIX::setsid() or die "setsid: $!\n"; exec @ARGV or die "exec: $!\n"')

# Runs the command $2... in a session and a process group of its own, and stops
# the group after $1 seconds. When the command ends, it also stops each process
# that the command left in the group, for example a server that the model
# started in the background. The command can be a function of this file.
run_limited() {
  local limit="$1" job timer status=0
  shift
  if [ "$(type -t "$1")" = function ]; then export -f "$1"; fi
  "${detached[@]}" "$BASH" -c '"$@"' run_limited "$@" &
  job=$!
  "${detached[@]}" "$BASH" -c 'sleep "$1"; echo "time limit: $1 s" >&2; kill -TERM -- "-$2"' timer "$limit" "$job" &
  timer=$!
  disown "$timer"  # No message when the timer stops.
  trap 'kill -TERM -- "-$job" "-$timer" 2> /dev/null; exit 130' INT TERM
  wait "$job" || status=$?
  trap - INT TERM
  kill -TERM -- "-$timer" "-$job" 2> /dev/null || true
  # The processes of the group need a moment to end; KILL ends each one that ignores TERM.
  sleep 2
  kill -KILL -- "-$job" 2> /dev/null || true
  return "$status"
}
