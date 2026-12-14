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
a stuck copy.
