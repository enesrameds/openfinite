# Test fixtures

These fixtures are trimmed from real public responses captured while building OpenFinite:

- `models.json` - selected entries from `https://opencode.ai/inference/go/v1/models`
- `console-go.html` - selected server-rendered model rows plus the public FAQ text from
  `https://opencode.ai/console/go`
- `go-docs.md` - the usage-limit and privacy excerpts from
  `https://opencode.ai/docs/console/go.md`

They intentionally include free, paid, region-restricted, limited-time, unlimited (`∞`) and
missing-field cases. Model lists are fixture-only and are never used by the application at runtime.
