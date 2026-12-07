# Centimane Claude repository entry

## Claude routing

Follow the [shared setup](AGENTS.md#set-up-a-packaged-development-checkout) to select the
committed package and make Centimane and OKF available. The Claude Code catalog is
`.claude-plugin/marketplace.json`. If the selected marketplace needs installation, run from the
checkout in the approved project scope:

```sh
claude plugin marketplace add "$PWD" --scope project
claude plugin install centimane@centimane --scope project
```

Open a fresh Claude Code session in that checkout and invoke `/centimane:adopt`. Check that
`/centimane:orchestrate` resolves and use the origin checks below for the Adopt skill, a linked
resource and a qualified role such as `centimane:advisor`. To update this installation, follow
[the Claude Code refresh steps](#refresh-the-claude-code-package).

Route Product discovery to Analyst and Elicit after establishing actual role discovery and
model selection for the selected project.

## Refresh the Claude Code package

Use the [shared refresh steps](AGENTS.md#refresh-a-packaged-development-checkout) to select
the intended revision in the marketplace source checkout. Identify the configured source for
`centimane@centimane` and the selected `plugins/centimane/` tree and version.

For a directory marketplace, the selected checkout can supply the package even if
`claude plugin list --json` omits the plugin or its `installPath`. In a fresh session, compare the
loaded Adopt skill's base directory, its linked distribution guide and the source Claude Code
reports for the qualified role with the selected tree. Use the loaded paths even when Claude Code
also reports an `installPath`. Compare the files with the intended package.
Use `python3 scripts/package-harness.py --check` to check the development checkout's marketplace
tree. Matching files establish package parity, and the loaded paths establish the session's
origin. If the fresh session matches, no reinstall is needed.

If Claude Code reports the plugin root and its default role directory without naming the role
file, confirm that the qualified role appears in native discovery. Match the loaded instructions
or a distinctive marker from a bounded role invocation to the expected file under that root.

For a cached installation, compare the files at the `installPath` reported by
`claude plugin list --json` with the selected tree. Confirm that the fresh session's skill,
resource and role sources agree with that installation. Report the origin as unresolved when a
required source is unavailable or the loaded paths disagree. A missing list entry or
`installPath` alone gives no basis for a reinstall.

For an approved upgrade of a cached installation, refresh the marketplace and advance the plugin
when the selected package has a newer version:

```sh
claude plugin marketplace update centimane &&
  claude plugin update centimane@centimane --scope project
```

When the Git revision changes but the plugin version stays the same, Claude Code can report
`up_to_date` and retain the old cache. If the files confirm a stale cache and the owner approves
a reinstall, refresh the marketplace and reinstall in the same project scope. The package will be
briefly unavailable in that scope. `--keep-data` retains its persistent plugin data.

```sh
claude plugin marketplace update centimane &&
  claude plugin uninstall centimane@centimane --scope project --keep-data &&
  claude plugin install centimane@centimane --scope project
```

Keep the existing project settings and OKF registrations. Repeat the package and fresh-session
origin checks after the refresh.

To test directory discovery in isolation, create a disposable checkout at the selected revision
using the [shared setup](AGENTS.md#set-up-a-packaged-development-checkout). In that checkout's
`.claude/settings.json`, enable `centimane@centimane` under `enabledPlugins`. Register
the checkout directory in a fresh Claude Code configuration and start a session:

```sh
fixture_config=$(mktemp -d "${TMPDIR:-/tmp}/centimane-claude.XXXXXXXX") &&
  (
    export CLAUDE_CONFIG_DIR="$fixture_config"
    claude plugin marketplace add "$PWD" --scope project &&
      claude
  )
```

Invoke `/centimane:adopt` in that session and use the same origin and file checks. Registration
and project settings changes are confined to the disposable configuration and checkout.

## Shared repository guidance

This import supplies the shared rules. Use the Claude routing above.

@AGENTS.md
