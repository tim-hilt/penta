#!/usr/bin/env bash
# Usage: scripts/loop.sh <project-directory>
#        scripts/loop.sh --tasks
#
# Implements the ready-for-agent tasks in <project-directory>/issues/ one pi session
# each, in file order and after their blockers, then reviews them all against
# <project-directory>/spec.md after every $review_every implemented tasks (unless only one task is left, which
# joins that review) and once more before exit if tasks remain unreviewed. When
# interrupted, the next run picks up the unreviewed tasks.
#
# With --tasks, does the same for the Penta Tasks that matching_tasks selects, fetched
# anew before each one, until none is left. They stay in-review for the user to close;
# unclear ones get the Tag needs-info, which the user removes after answering.

set -uo pipefail

source "$(dirname "$0")/lib/loop-common.sh"

# Only one loop runs at a time: wait for /tmp/loop.lock, then hold it until exit.
# Before anything else, or the running loop's session would look like an interrupted one.
lock_dir=/tmp/loop.lock
if ! mkdir "$lock_dir" 2>/dev/null; then
  status_set "Waiting for $lock_dir to be released"
  until mkdir "$lock_dir" 2>/dev/null; do sleep 10; done
  status_stop
fi
previous_exit_trap=$(trap -p EXIT | sed -E "s/^trap -- '(.*)' EXIT\$/\1/")
trap 'rmdir "$lock_dir" 2>/dev/null; '"$previous_exit_trap" EXIT

directory=${1:-} # kept as given, so paths stay relative to the cwd
if [[ $directory == --tasks ]]; then
  start_loop penta-tasks
else
  init_loop "$directory"
fi

review_every=5

# Writes to $1 the log sections since the last review: implementations, test
# failures and fixes, without quota noise, so a review doesn't read the whole log.
write_review_context() {
  awk '
    /^[^ ]+ reviewed in [0-9]/ { kept = ""; keep = 0; next }
    /^([^ ]+ implemented in |make test failed after |Fix attempt [0-9]+ after )/ { keep = 1 }
    /^(Claude (weekly|5-hour) window exhausted|pi hit a Claude rate limit|Still blocked, not implemented|penta sync failed|[^ ]+ not implemented)/ { keep = 0 }
    keep { kept = kept $0 "\n" }
    END { printf "%s", kept }
  ' "$log_file" >"$1"
}

# --- Unreviewed tasks ------------------------------------------------------------
# Kept in a file, so an interrupted run still owes their review: the commit they started
# from, then one task per line, the latest last. No file means nothing to review.

unreviewed_file="logs/$name.unreviewed.state"

unreviewed_base() { head -n 1 "$unreviewed_file"; }
unreviewed_tasks() { [[ ! -f $unreviewed_file ]] || tail -n +2 "$unreviewed_file"; }
unreviewed_count() { unreviewed_tasks | grep -c ''; }

# Same for every run that works on the same batch, so an interrupted review is resumed.
review_session() { echo "review-$name-$(unreviewed_base | cut -c 1-12)"; }

# Records task $1 before its implementation, so no commit of it can go unnoticed.
record_unreviewed() {
  forget_unreviewed "$1"
  [[ -f $unreviewed_file ]] || git rev-parse HEAD >"$unreviewed_file"
  printf '%s\n' "$1" >>"$unreviewed_file"
}

# Removes task $1, which wasn't implemented. The base stays if there are commits since.
forget_unreviewed() {
  [[ -f $unreviewed_file ]] || return 0
  grep -vxF -e "$1" "$unreviewed_file" >"$unreviewed_file.new.state"
  mv "$unreviewed_file.new.state" "$unreviewed_file"
  if (($(unreviewed_count) == 0)) && [[ $(unreviewed_base) == "$(git rev-parse HEAD)" ]]; then
    rm "$unreviewed_file"
  fi
}

# Usage: catch_up <is-implemented-command> <review-command> [task-prefix]
# Finishes what an interrupted run left: its review, or the tests after its last task.
# A half-implemented task is left to the main loop, which selects it again.
catch_up() {
  local last
  [[ -f $unreviewed_file ]] || return 0
  if [[ $resume_session == "$(review_session)" ]]; then
    "$2"
    return
  fi
  last=$(unreviewed_tasks | tail -n 1)
  [[ -n $last ]] || return 0
  if "$1" "${3:-}$last"; then
    gate_on_tests "${3:-}$last"
  else
    forget_unreviewed "$last"
  fi
}

# --- Penta Tasks (--tasks) -------------------------------------------------------

# Syncs, so Tasks added on other Devices are seen. Fails while the app Syncs, hence the
# retries; without a Sync the loop goes on with the Tasks on this Device.
sync_tasks() {
  local output try
  for try in 1 2 3; do
    output=$(penta sync 2>&1) && return 0
    ((try == 3)) || sleep 10
  done
  log_section "penta sync failed" "$output"
  printf 'penta sync failed; continuing with the Tasks on this Device: %s\n' "$output" >&2
}

# Prints a JSON array of the Tasks to implement, oldest first, but an interrupted one
# before all others. Leaves out those attempted in this run and those with a Blocker
# that isn't in-review yet.
matching_tasks() {
  penta tasks list --json | jq -c --arg attempted "$attempted" --arg resume "$resume_session" '
    map(select(.tags | index("in-review")) | .id) as $in_review
    | map(select(
        (.tags | index("penta")) and
        (.tags | index("in-review") or index("needs-info") or index("backlog") | not) and
        .priority <= 3 and
        (.["blocked-by"] - $in_review == []) and
        (.id as $id | $attempted | split(" ") | index($id) | not)))
    | sort_by("loop-penta-tasks-" + .id != $resume)'
}

# Whether the Task with the id $1 is tagged in-review.
is_in_review() {
  penta tasks show "$1" --json | jq -e '.tags | index("in-review")' >/dev/null
}

# Reviews the unreviewed Tasks.
review_tasks() {
  local session context_file base id batch=""
  session=$(review_session)
  base=$(unreviewed_base)
  for id in $(unreviewed_tasks); do
    batch+="$(penta tasks show "$id" --json || echo "$id (no longer available)")"$'\n'
  done
  context_file="logs/$name/$session.context.log"
  mkdir -p "logs/$name"
  write_review_context "$context_file"
  run_pi "Reviewing Penta Tasks" claude-opus-5-5 medium "$session" \
    "/skill:software-design review \`git diff $base\`, which implements these Penta Tasks:

$batch
Check that each Task is fully solved, and implement whatever is missing yourself. Also consider @$context_file, the loop log since the last review, to understand how we got to the current state. Pay special attention to correctness and simplicity. Fix found issues right away.

Only if a Task can't be completed without an answer from the user, append your questions to its Description, keeping the existing text, and run \`penta tasks edit <id> --remove-tag in-review --add-tag needs-info\`. If \`penta\` reports only a failed Sync, the change is kept; carry on. Never close Tasks.

Commit your changes, if any, $commit_wording Don't mention Tasks, their IDs or the review."
  rm "$unreviewed_file"
  log_section "$name reviewed in $status_elapsed" "$pi_output"
}

loop_tasks() {
  local tasks task id before
  local commit_wording="using a short message with the prefix AGENTS.md prescribes, describing what you fixed."
  fix_commit_instruction="$commit_wording Don't mention the Task or its ID."
  attempted=""
  # Log anew, unless the next review still needs the log.
  [[ -f $unreviewed_file ]] || : >"$log_file"
  catch_up is_in_review review_tasks

  while true; do
    sync_tasks
    tasks=$(matching_tasks) || { echo "Could not list the Penta Tasks." >&2; exit 1; }

    if [[ $tasks == "[]" ]]; then
      (($(unreviewed_count) > 0)) || break
      review_tasks
      continue # Tasks may have been added meanwhile
    fi
    # A single Task left joins this batch's review instead of getting its own.
    if (($(unreviewed_count) >= review_every && $(jq length <<<"$tasks") != 1)); then
      review_tasks
      continue
    fi

    task=$(jq '.[0]' <<<"$tasks")
    id=$(jq -r .id <<<"$task")
    attempted+=" $id"
    before=$(git rev-parse HEAD)
    record_unreviewed "$id"

    run_pi "Implementing $id: $(jq -r .title <<<"$task")" claude-sonnet-5-5 medium "loop-$name-$id" \
      "/skill:tdd implement this Penta Task:

$task

Look at its attachments, if any. Apply software-design best practices during the implementation. The Task may be terse: explore the code to work out what is meant.

When you're finished, commit using a short changelog-ready message with the prefix AGENTS.md prescribes. Describe the change itself and don't mention the Task or its ID. Then run \`penta tasks edit $id --add-tag in-review\`.

If the Task is too unclear to implement, change no code. Append your questions to its Description, keeping the existing text, and run \`penta tasks edit $id --add-tag needs-info\` instead.

If \`penta\` reports only a failed Sync, the change is kept; carry on. Never close Tasks or edit other ones."

    if [[ $(git rev-parse HEAD) == "$before" ]] && ! is_in_review "$id"; then
      forget_unreviewed "$id"
      log_section "$id not implemented" "$pi_output"
      printf 'Not implemented: %s (see %s)\n' "$id" "$log_file" >&2
      continue
    fi
    log_section "$id implemented in $status_elapsed" "$pi_output"
    gate_on_tests "$id"
  done

  [[ -n $attempted ]] || echo "No matching Penta Tasks found."
}

if [[ $directory == --tasks ]]; then
  loop_tasks
  if [[ -n $resume_session ]]; then
    printf 'Interrupted session %s was not resumed. Open it with: pi --session-id %s\n' \
      "$resume_session" "$resume_session" >&2
  fi
  exit 0
fi

# --- Issue files (<project-directory>) -------------------------------------------

tasks_dir="$directory/issues"
spec_file="$directory/spec.md"

shopt -s nullglob
tasks=("$tasks_dir"/*.md) # glob expansion is sorted
shopt -u nullglob

# The ticket numbers on the `**Blocked by:**` line of $1 that are not yet
# implemented (Status in-review or done), space-separated; empty if none.
pending_blockers() {
  local number blocker pending=""
  for number in $(grep -Ei '^\*{0,2}Blocked by:' "$1" | grep -oE '\b[0-9]{2}\b'); do
    blocker=$(compgen -G "$tasks_dir/$number-*.md" | head -n 1)
    if [[ -z $blocker ]] || ! has_status "$blocker" 'in-review|done'; then
      pending+="$number "
    fi
  done
  echo "${pending% }"
}

is_implemented() { ! has_status "$1" 'ready-for-agent'; }

# Reviews the unreviewed tasks.
review() {
  local session context_file base
  session=$(review_session)
  base=$(unreviewed_base)
  context_file="logs/$name/$session.context.log"
  mkdir -p "logs/$name"
  write_review_context "$context_file"
  run_pi "Reviewing $spec_file" claude-opus-5-5 medium "$session" \
    "/skill:software-design review \`git diff $base\` according to @$spec_file. It implements these tickets in $tasks_dir:

$(unreviewed_tasks)

Also consider @$context_file, the loop log since the last review, to understand how we got to the current state. Pay special attention to correctness and simplicity. Fix found issues right away. If an issue is fully implemented, then please set its Status line to 'done'. Commit your changes using the commit-message 'Reviewed $spec_file'."
  rm "$unreviewed_file"
  log_section "$spec_file reviewed in $status_elapsed" "$pi_output"
}

# Number of ready-for-agent tasks not yet run.
remaining_tasks() {
  local count=0 task_file
  for task_file in ${tasks[@]+"${tasks[@]}"}; do
    has_status "$task_file" 'ready-for-agent' || continue
    [[ $attempted == *" $task_file "* ]] || count=$((count + 1))
  done
  echo "$count"
}

implemented=0
attempted=" " # tasks already run: one whose Status the agent did not update runs only once

catch_up is_implemented review "$tasks_dir/"

# Passes repeat until one implements nothing, so a task blocked by a
# later-numbered task runs in the pass after its blocker.
progress=1
while ((progress)); do
  progress=0
  for task_file in ${tasks[@]+"${tasks[@]}"}; do
    # A single task left joins this batch's review instead of getting its own.
    if (($(unreviewed_count) >= review_every && $(remaining_tasks) != 1)); then review; fi

    # Re-read the Status every time; earlier implementations may change later tasks.
    has_status "$task_file" 'ready-for-agent' || continue
    [[ $attempted == *" $task_file "* ]] && continue
    [[ -z $(pending_blockers "$task_file") ]] || continue
    attempted+="$task_file "
    record_unreviewed "$(basename "$task_file")"

    run_pi "Implementing $task_file" claude-sonnet-5-5 medium "loop-$name-$(basename "$task_file" .md)" \
      "/skill:tdd implement the task described in @$task_file. Apply software-design best practices during the implementation. Tick off all completed bullet points in $task_file and set its Status line to in-review when you're finished. Commit the implementation using the commit-message 'Implement $task_file'."
    log_section "$task_file implemented in $status_elapsed" "$pi_output"
    gate_on_tests "$task_file"

    implemented=$((implemented + 1))
    progress=1
  done
done

still_blocked=""
for task_file in ${tasks[@]+"${tasks[@]}"}; do
  has_status "$task_file" 'ready-for-agent' || continue
  [[ $attempted == *" $task_file "* ]] && continue
  still_blocked+="$task_file (waits for $(pending_blockers "$task_file"))"$'\n'
done
if [[ -n $still_blocked ]]; then
  log_section "Still blocked, not implemented" "$still_blocked"
  printf 'Still blocked, not implemented:\n%s' "$still_blocked" >&2
fi

if (($(unreviewed_count) > 0)); then
  review
elif ((implemented == 0)); then
  echo "No ready-for-agent tasks found."
fi

if [[ -n $resume_session ]]; then
  printf 'Interrupted session %s was not resumed; its task is no longer ready-for-agent. Open it with: pi --session-id %s\n' \
    "$resume_session" "$resume_session" >&2
fi
