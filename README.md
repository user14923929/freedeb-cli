# freedeb

A lightweight CLI for installing, removing, and upgrading `.deb` packages
published on the freedeb website — without needing to set up your own APT
repository or GPG-signed index.

`freedeb` is a thin client on top of `apt`/`dpkg`: it downloads a `.deb`
file, verifies its SHA-256 checksum, and hands off installation to `apt`
so system dependencies are resolved normally. A small local registry
keeps track of which installed packages came from freedeb, so they can
be cleanly removed or upgraded later.

## Features

- `freedeb install <name>` — download, verify checksum, install via `apt`
- `freedeb remove <name>` — remove a freedeb-installed package (`--purge` supported)
- `freedeb update` — refresh the local package index
- `freedeb upgrade [name]` — upgrade one package, or all freedeb packages if omitted
- `freedeb list` — show packages currently installed via freedeb

Installed packages are held via `apt-mark hold` so a routine `apt upgrade`
won't silently replace or downgrade them; `freedeb upgrade` is the
intended way to update them.

## Installation

### From a `.deb` release

Download the latest `.deb` from the [Releases](../../releases) page,
then:

```bash
sudo apt install ./freedeb_*.deb
```

### From source

```bash
git clone https://github.com/user14923929/freedeb-cli.git
cd freedeb-cli
cargo build --release
sudo install -Dm755 target/release/freedeb /usr/local/bin/freedeb
```

## Usage

```bash
freedeb update
freedeb install my-app
freedeb list
freedeb upgrade
freedeb remove my-app --purge
```

By default the client talks to `https://freedeb.example.org`. Point it
at a different index with:

```bash
export FREEDEB_SERVER=https://your-freedeb-instance.example
```

## How it works

1. `freedeb` fetches package metadata (name, version, arch, download URL,
   SHA-256) from the freedeb index server.
2. The `.deb` file is downloaded to a temp directory and its checksum is
   verified before anything is installed.
3. `apt install ./file.deb` is used instead of `dpkg -i`, so missing
   system dependencies are resolved automatically from your distro's
   normal repositories.
4. A local registry (`~/.local/share/freedeb/registry.json`) maps the
   freedeb package name to the actual dpkg package name, since they may
   differ.

## Architecture

Install/remove logic sits behind an `IInstallBackend` trait
(`src/backend/mod.rs`), currently implemented by `AptBackend`. This
keeps the door open for alternative backends (e.g. a pure `dpkg` fallback)
without touching command logic.

## Building a `.deb` yourself

```bash
cargo install cargo-deb
cargo build --release
cargo deb --no-build
```

The resulting package will be in `target/debian/`.

## Security notes

- Every download is checksum-verified against the value published in the
  index before installation.
- `freedeb` does not manage GPG trust or code-sign packages itself — it
  is intentionally simpler than a full APT repository. Only install
  packages from maintainers you trust.

## License

GPL-3.0-only. See [LICENSE](LICENSE).