---
type: Contract
title: Centimane render command contract
description: >-
  Historical invocation, candidate and failure guarantees for the former repository
  renderer.
refinement: Sketched
deprecated: true
depends_on:
- /architecture/assets/composition
status: deprecated
---
# Centimane render command contract

This contract records the former standalone `render` interface for readers of earlier renderer
designs. Centimane retired the command when package composition moved to the maintainer-local
marketplace build. Maintainers now use `python3 scripts/package-harness.py` to build the package.
Consumers select the committed marketplace package and confirm discovery in their host.
[Local marketplace build](../../technical-design/runtime/local-marketplace-build.md) ·
[Source composition](composition.md)

Under the earlier interface, the caller selected a format 2 configuration, one or both configured
repository hosts, and a new scratch destination. The renderer resolved effective Centimane sources and
generated a complete candidate for the selection. A successful candidate could feed an authorized
checkout update. Host discovery and execution required separate observations.
[Scoped writes and observed host activation](../invariants/bounded-command-effects.md)

## Invocation

```text
<renderer-cli> render --config <file> --host <codex|claude> [--host <codex|claude>]
                      --output <new-directory> [--entry] [--plugin]
```

| Input | Contract |
| --- | --- |
| `--config` | Required once. A regular configuration file after resolution. Its resolved directory supplies the adjacent `okf-catalog.yaml`. |
| `--host` | Required at least once. Each value must be configured and distinct. The repository hosts are `codex` and `claude`. |
| `--output` | Required once. The final path entry must be absent under an existing directory outside the protected checkout boundaries. This destination boundary is enforced by preflight with exit `2`. The resulting absolute path must be UTF-8 without carriage returns or newlines. |
| `--entry` | Optional once. Include the configured repository entry for every selected host. A missing configured entry rejects the request. Omitting the flag emits no entry files. |
| `--plugin` | Optional once. Render shared resource references relative to their final marketplace skill paths. Use a starter configuration whose shared resource targets are in its adjacent `harness-src/` tree. The candidate still uses the selected host output paths for the packager to assemble. |

Each valued option takes its value as the next argument. Relative configuration and output paths
are resolved from the invocation directory. Source locations follow the renderer configuration.
The renderer protects the checkout containing the resolved configuration and checkouts identified
through the supplied configuration path, including through directory symlinks. Without a
containing checkout for the resolved configuration, its directory is the protected root.
The renderer requires native `okf` on `PATH` and Unix directory access.
[Renderer configuration](../../technical-design/runtime/renderer-configuration.md)

## Result and failure

On exit `0`, standard output is one newline-terminated absolute candidate path. The candidate
contains the complete set of generated repository-relative files for the selected hosts, including
effective agents, skills and any declared resources delivered as files. Repository candidates
include one copy of each consumed shared resource per selected host, referenced from consuming
skills. Plugin candidates reference the selected package's included shared source. Identical
stable inputs and selections produce the same
paths, bytes and file modes. Generated files use mode `0644`, or `0755` for resources
declared executable. The target checkout receives no candidate files.

The one-line path is the return value for terminal and shell callers. The optional diagnostics
describe separate uses of Centimane configuration or generated candidates.
[Proposed diagnostic interface](../coordination/cli-assessments.md#proposed-centimane-diagnostics)

| Exit | Meaning and effects |
| --- | --- |
| `0` | The complete candidate was written and its location reported. |
| `2` | Invocation or preflight rejected. Examples include duplicate options or hosts, unknown arguments, invalid configuration or sources, an unsafe output path, or an existing destination. The named candidate destination is untouched. |
| `1` | Execution failed. Examples include failure to run OKF, an incomplete or invalid native response, scratch writes, or result delivery. A failure or interruption can leave a partial candidate, or a complete candidate whose success path could not be reported. |

Diagnostics go to standard error. Size warnings are advisory diagnostics and never change the exit
status. The scratch parent can also hold private temporary OKF reads. Only a successful render
establishes a usable candidate. Preserve existing contents if a destination already exists, and
retry after failure or interruption with a fresh destination.

The scratch writer consumes one validated file map. Each entry supplies one repository-relative
path, exact bytes and the executable flag. A configuration or composition failure leaves the
destination absent or preserves its existing contents. If the destination changes after
preflight, the writer checks the pinned parent and requires exclusive directory creation before
writing. The command reports a path only after the files are written and the candidate directory
still has the expected identity.
[Render technical design](../../technical-design/runtime/assets-and-hosts.md#repository-render-command)
· [Selected host output updates](../../technical-design/runtime/selected-host-output-updates.md)
