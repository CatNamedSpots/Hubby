# Publish M01

Run from the repository root in Bash after pushing main. Use an authenticated GitHub CLI account with permission to manage milestones and issues. Requires jq. Run once at a time. The commands reuse an exact milestone title and skip existing issue IDs across all milestones and states. Review skipped or closed entries manually. An API error stops publication. Rerun after correcting it.

```bash
(
  set -euo pipefail
  repo=CatNamedSpots/Hubby
  api="repos/$repo"
  title=$(sed -n '1s/^# //p' docs/issues/M01.md)
  milestones=$(gh api --paginate "$api/milestones?state=all&per_page=100" |
    jq -rs --arg title "$title" '[.[][] | select(.title == $title)] |
      if length > 1 then error("Duplicate milestone")
      elif length == 1 and .[0].state != "open" then error("Closed milestone")
      else .[0].number // empty end')
  if [[ -z "$milestones" ]]; then
    description=$(tail -n +3 docs/issues/M01.md |
      sed -E "s@\\(([0-9]+\\.[0-9]+\\.md)\\)@(https://github.com/$repo/blob/main/docs/issues/\\1)@g")
    milestones=$(gh api --method POST "$api/milestones" -f title="$title" \
      -f description="$description" --jq .number)
  fi
  for id in 01.1 01.2; do
    file="docs/issues/$id.md"
    title=$(sed -n '1s/^# //p' "$file")
    matches=$(gh api --paginate "$api/issues?state=all&per_page=100" |
      jq -r --arg id "${id/./[.]}" '.[] | select(.pull_request == null) |
        select(.title | test("(^|[^0-9.])" + $id + "([^0-9.]|$)")) | .html_url')
    if [[ -n "$matches" ]]; then
      printf 'Skipping %s, review %s\n' "$id" "$matches"
      continue
    fi
    gh api --method POST "$api/issues" -f title="$title" \
      -F milestone="$milestones" -f body="$(tail -n +3 "$file")" --jq .html_url
  done
)
```
