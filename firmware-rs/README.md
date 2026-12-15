# Firmware (Rust, active)

Pico 2 W firmware for Gluckuk, written in Rust against `embassy-rp`.
This is the active firmware going forward -- see `../firmware/README.md`
for the superseded C version this replaced at Milestone 2.

## Why Rust

A toolchain spike confirmed FreeBSD's own `rustup`-based toolchain
(not the ports-packaged `rustc`, which has no cross-target mechanism
at all) supports this chip's target cleanly, with no real gotchas --
`rustup target add thumbv8m.main-none-eabihf` just works. Chosen over
keeping the proven C driver and writing only new code in Rust: most
of the actual remaining work (WiFi, networking, reconnection logic)
is new regardless of language, so a consistent single-language
codebase won out over avoiding a from-scratch ST7789 driver rewrite.

## Toolchain setup

```sh
pkg install rustup-init
rustup-init --profile minimal --default-toolchain none -y
rustup default stable
rustup target add thumbv8m.main-none-eabihf
```

The target is `thumbv8m.main-none-eabihf` -- hard-float ABI. Confirmed
directly against `embassy-rp`'s own `Cargo.toml` metadata for the
`rp235xa` feature; don't assume the plain `eabi` variant works here.

## elf2uf2-rs: install from git, not crates.io

The published crates.io release (2.2.0) predates both the
`convert`/`deploy` subcommand restructuring and RP2350 family-ID
support entirely -- confirmed via an open "when will there be a new
release?" issue upstream. Installing the normal way gets you a tool
that silently produces an `rp2040`-family `.uf2`, which the Pico 2's
bootloader correctly ignores (looks exactly like a stuck flash, not
an error):

```sh
cargo install --git https://github.com/JoNil/elf2uf2-rs elf2uf2-rs
```

## Detecting the device

Before building, confirm the board is actually present and in the
right mode.

**Normal run mode** (already-flashed firmware running) shows up as a
serial device, not a mass-storage drive:

```sh
ls /dev/cuaU* /dev/ttyU* 2>&1
```

**BOOTSEL mode** (hold the BOOTSEL button while plugging in USB, or
while pressing reset) shows up as a FAT mass-storage mount instead.
Find the actual mount point before copying anything -- don't assume
a fixed path:

```sh
mount | grep -i msdosfs
```

If nothing shows up in either mode, the most common cause is a
cable that's power-only (no data lines) -- not a firmware or
toolchain problem.

## WiFi credentials

`build.rs` resolves `WIFI_SSID`/`WIFI_PASSWORD` before every build,
regardless of which binary is being built -- checking an environment
variable first, falling back to `pass show gluckuk/wifi-ssid` /
`pass show gluckuk/wifi-password` locally. Resolved values are baked
in at compile time via `cargo:rustc-env`, so `wifi_join.rs` (and
anything else that needs them) reads them through `env!("WIFI_SSID")`.

**Local setup** -- populate both entries once:

```sh
pass insert gluckuk/wifi-ssid
pass insert gluckuk/wifi-password
```

`pass` needs its GPG key unlocked before building, and a build running
without an interactive terminal can't satisfy a `pinentry` prompt on
its own. Warm the `gpg-agent` cache once per session before building:

```sh
pass show gluckuk/wifi-ssid >/dev/null
```

**CI** sets `WIFI_SSID`/`WIFI_PASSWORD` as GitHub Actions repository
secrets, injected as environment variables in the workflow -- no
`pass`/GPG involved there at all, since the env-var check comes first.

**Worth knowing**: this protects secrets from ever touching git or
CI logs, but the compiled `.uf2` itself still contains the plaintext
password -- an inherent limit of baking WiFi credentials into
firmware with no secure element, not something this setup is meant
to solve. Treated as an accepted trade-off for a personal robot on a
home network, not a real threat model concern here.

## Building

```sh
cd firmware-rs
cargo build --release --bin display_test
```

Binaries live under `src/bin/` -- cargo only auto-discovers targets
there, not loose files directly in `src/`.

## Flashing

Same BOOTSEL mass-storage process as the C firmware, but the UF2
conversion needs the explicit RP2350 family flag -- omitting it
silently defaults to `rp2040`:

```sh
elf2uf2-rs convert --family rp2350-arm-s \
  target/thumbv8m.main-none-eabihf/release/display_test \
  gluckuk-fw.uf2
```

Hold **BOOTSEL**, plug the Pico 2 W in via USB, release once
connected. On FreeBSD, the `msdosfs` autofs mount for the BOOTSEL
drive defaults to root-owned, so the copy needs `doas`:

```sh
doas cp gluckuk-fw.uf2 /path/to/mounted/device/
```

A ~30 second flash time for a small binary is normal, not a sign of
a stuck copy. The board should automatically reboot into the new
firmware and drop off the mass-storage mount once the write
completes.

## Troubleshooting

**Copy finishes but the board never reboots / stays in BOOTSEL
mode**: almost always a missing or wrong `--family` flag on the
`elf2uf2-rs convert` step. The bootloader silently ignores a `.uf2`
whose family ID doesn't match the chip -- this looks exactly like a
stuck or failed copy, but isn't one. Re-run the convert step with
`--family rp2350-arm-s` explicit.

**`elf2uf2-rs: unexpected argument '--family'` or no `convert`/
`deploy` subcommands at all**: the crates.io-published release
(2.2.0) predates RP2350 support entirely. Reinstall from git:

```sh
cargo install --git https://github.com/JoNil/elf2uf2-rs elf2uf2-rs
```

**`duplicate symbol: __pender` at link time**: `embassy-executor`'s
features list has a conflicting cortex-m integration enabled
alongside `embassy-rp`'s own (`executor-thread`/`executor-interrupt`).
`embassy-executor` should only specify `features = ["defmt"]` here --
no `platform-cortex-m` or similar.

**No serial/debug console exists yet** -- this firmware doesn't
implement any USB communication (unlike the old C firmware's CDC
link). The only way to confirm it's doing the right thing right now
is visual: does the display show what it should. A real debug
console is expected to come back once the WiFi milestone lands, but
isn't optional-extra right now -- it simply doesn't exist.
