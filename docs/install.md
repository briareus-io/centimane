# Install Centimane

## Install the CLI

Install the [native OKF CLI](https://github.com/briareus-io/okf/releases) 0.7.0 or later
for your Unix platform and put it on `PATH`. The optional host OKF plugin also needs version
0.7.0 or later.

From the [Centimane release downloads](https://github.com/briareus-io/centimane/releases), select
a release that lists your platform and host. Enter its numeric version when prompted, such as the
digits following the `v` in its release tag.

```sh
printf 'Centimane release version: '
read -r centimane_version
curl --fail --location --proto '=https' --proto-redir '=https' \
  "https://github.com/briareus-io/centimane/releases/download/v${centimane_version}/install.sh" \
  -o install.sh
```

Review the downloaded file, then install that same version:

```sh
sh install.sh "$centimane_version"
```

The installer detects your platform (macOS or Linux, x86_64 or ARM64), verifies the archive
checksum, checks that the binary reports the selected version and installs it to `~/.local/bin`.
It needs curl, tar, and sha256sum or shasum. Supply a second argument to choose another
installation directory. To update or roll back, select that release's version. It does not edit
shell configuration or use administrator privileges. macOS binaries are signed and notarized;
Linux binaries are statically linked.

To install manually instead, download `centimane-<version>-<target-triple>.tar.gz` and
`SHA256SUMS` from the release. In the download directory, set `archive` to the exact filename.

```sh
archive='centimane-<version>-<target-triple>.tar.gz'
if checksum=$(awk -v archive="$archive" '$2 == archive' SHA256SUMS) && [ -n "$checksum" ]; then
  if [ "$(uname -s)" = Darwin ]; then
    printf '%s\n' "$checksum" | shasum -a 256 -c -
  else
    printf '%s\n' "$checksum" | sha256sum -c -
  fi
else
  printf 'Missing checksum for %s\n' "$archive" >&2
  false
fi
```

After verification succeeds, extract `centimane` from the archive and put it on your `PATH`. Run `centimane --version` to confirm the selected version. If there is no binary archive for
your platform, see the [source build instructions](../README.md#local-centimane-setup).

In the shell that will start your host, check both executables.

```sh
okf --version && centimane --version
```

## Install the host plugin

From the project where you want to use Centimane, select the marketplace. Use the distribution
repository below, or set the variable to your approved marketplace checkout.

```sh
marketplace_source=https://github.com/briareus-io/centimane.git
```

### Claude Code

Register the marketplace and install the plugin in project scope.

```sh
claude plugin marketplace add "$marketplace_source" --scope project &&
  claude plugin install centimane@centimane --scope project
```

Open a fresh Claude Code session in the project and invoke `/centimane:adopt`. Have Adopt confirm
the package and a qualified role such as `centimane:advisor`.

### Codex

Use your selected host configuration. Role registration needs Python 3.11 or later.

```sh
codex plugin marketplace add "$marketplace_source" &&
  codex plugin add centimane@centimane
```

Open a fresh project session and invoke `$centimane:adopt`. Choose project or personal scope for
its role registration helper. After registration, reopen the project and ask Adopt to confirm the
packaged roles. For upgrades or migration, see the
[adoption guide](../package/harness-src/resources/distribution/README.md#adopt-from-a-marketplace).

After Adopt confirms the package and roles, [start your product knowledge base](getting-started.md).
