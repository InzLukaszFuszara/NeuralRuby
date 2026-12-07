def table_text:
  gsub("[[:cntrl:]]"; " ")
  | explode
  | map(
      if (. >= 33 and . <= 47) or (. >= 58 and . <= 64)
         or (. >= 91 and . <= 96) or (. >= 123 and . <= 126)
      then "&#\(.);"
      else [.] | implode
      end
    )
  | join("");

map(.[])
| map(select(.state == "closed"))
| sort_by(.closed_at, .number)
| reverse
| . as $milestones
| "# Closed Milestones",
  "",
  "This page is generated from GitHub milestones. See [Milestone notes](\($repo_url)/wiki/Milestone-Notes) for delivered changes and verification.",
  "",
  (if ($milestones | length) == 0 then
    "No milestones are closed yet."
  else
    "| Milestone | Closed (UTC) |",
    "| --- | --- |",
    ($milestones[] | "| [\(.title | table_text)](\($repo_url)/milestone/\(.number)) | \(.closed_at[:10]) |")
  end)
