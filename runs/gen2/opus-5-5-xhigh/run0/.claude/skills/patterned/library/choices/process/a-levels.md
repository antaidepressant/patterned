---
authors:
  - Joern Barthel
checked-by:
  - "commit-msg hook: git interpret-trailers --parse \"$1\" | grep -qE '^A-Level: A[0-3]$'"
contexts: [developer-tools]
description: Labels each commit with the level of human attention in a Git trailer, so that a reviewer knows how much attention a change has received.
ecosystem: any
version: 1
---

# Attention levels

1. Label each commit with its A-level, the level of human attention, as https://a-levels.antaidepressant.com/ defines: A0, A1, A2 or A3.
2. Take the A-level from the human. You can infer an A-level from the work and propose it. The human must agree to it before you commit.
3. Put the A-level as a Git trailer in the trailer block of the commit message, for example `A-Level: A1`. When the parts of a commit have different A-levels, use the highest number.

The levels:

1. A0: A human wrote the artefact, and an AI helped as a reviewer at most. Use it for the analysis of a problem, for a proposal, and for a text from one human to another.
2. A1: A human can represent the artefact as if the human wrote it, and an AI wrote or changed only minor parts. Use it for critical abstractions, for business logic, and for a text from one human to another.
3. A2: An AI wrote the artefact, and a human reviewed it carefully. Use it for logic that is not critical, for boilerplate and for artefacts with a low risk.
4. A3: An AI wrote the artefact, and a human reviewed it cursorily or not at all. Use it for throwaway artefacts, for example prototypes or spikes.

The hook checks only that the trailer exists and holds A0 to A3. A reviewer looks for an A-level that the human did not agree to. The hook skips a merge commit, because a merge commit takes the A-levels of the commits that it merges. A squash merge makes no merge commit, so its commit needs the trailer. A reviewer also checks the lines that resolve a conflict in a merge commit, because they have no A-level.

To show the A-level of each line of a file, run the script below with the arguments of `git blame`. The script prints `-` for a line without an A-level: a line that is not committed, or a line of a commit without the trailer, for example a merge commit.

```sh
#!/bin/sh
# Prints each line of a file with the A-level of the commit that last changed it.
# Usage: a-level-blame [<git blame options>] [<rev>] [--] <file>
git blame -ls --root "$@" | awk '
  BEGIN { cmd = "git log --all --format=\"%H %(trailers:key=A-Level,valueonly,separator=%x2C)\""
          while ((cmd | getline) > 0) level[$1] = $2 }
  { sub(/^[^ ]+/, level[$1] != "" ? level[$1] : "-"); print }'
```

## Rationale

In each project, each commit states the attention of a human in its trailer, and the `commit-msg` hook rejects a commit without a valid trailer. A reviewer can thus give each change the attention that its level needs, and `git blame` shows the level of each line through its commit. A human needs much more time to write than to read, and an AI inverts this relation: hours of human attention for an artefact of minutes are a waste. The label also shows whether an artefact fits its context, because a critical abstraction needs more attention than a helper script.

## Setup

Add a `commit-msg` hook with the script below, in the hook manager of the project or in `.git/hooks/commit-msg`.

```sh
#!/bin/sh
git rev-parse -q --verify MERGE_HEAD >/dev/null && exit 0
git interpret-trailers --parse "$1" | grep -qE '^A-Level: A[0-3]$' || {
  echo "commit-msg: the A-Level trailer (A0 to A3) is missing" >&2
  exit 1
}
```

## Teardown

Delete the `commit-msg` hook of the setup.
