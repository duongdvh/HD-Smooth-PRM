"""Check candidate branches in pairs before integration (Python 3, Git 2.38+).

Run inside the repository after fetching the candidate revisions:
    python scripts/check-pr-overlap.py origin/feature-a origin/feature-b

Exit 0 for clean pairs, 1 for conflicts, 2 for an invalid input or Git error.
The check uses Git's merge machinery without changing the index or working tree.
A clean pair still requires a build and functional testing after integration.
"""

import argparse
from itertools import combinations
import subprocess
import sys


def git(*args):
    return subprocess.run(["git", *args], capture_output=True, text=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("revisions", nargs="+")
    args = parser.parse_args()
    if len(args.revisions) < 2:
        parser.error("provide at least two revisions")

    commits = {}
    for revision in args.revisions:
        result = git("rev-parse", "--verify", "--end-of-options", revision + "^{commit}")
        if result.returncode:
            parser.error(f"invalid commit: {revision}")
        commit = result.stdout.strip()
        if commit in commits:
            parser.error(f"{revision} and {commits[commit]} identify the same commit")
        commits[commit] = revision

    conflicts = False
    for left, right in combinations(commits, 2):
        result = git("merge-tree", "--write-tree", "--name-only", left, right)
        pair = f"{commits[left]} + {commits[right]}"
        if result.returncode == 0:
            print(f"CLEAN {pair}")
        elif result.returncode == 1:
            conflicts = True
            print(f"CONFLICT {pair}")
            for path in result.stdout.partition("\n\n")[0].splitlines()[1:]:
                print(f"  {path}")
        else:
            print(f"{pair}: {result.stderr.strip()}", file=sys.stderr)
            return 2
    return int(conflicts)


if __name__ == "__main__":
    sys.exit(main())
