# Gluckuk

A remote control and telemetry companion for [Fluffbug](https://github.com/deshipu/fluffbug),
a four-legged walking robot I'd already built. A Raspberry Pi Pico 2 W
drives a small screen and four buttons, joins Fluffbug's own WiFi
network directly, and lets me steer it and watch its gait in real
time -- no phone, no browser, no separate controller board.

This started as something else entirely -- a pocket FreeBSD cyberdeck
running a full GEM desktop. Got as far as actually flashing real
firmware before realizing the screen it was built around is too small
to run a desktop on at all. Rather than force it, the same hardware
found a better job.

## Why "Gluckuk"

My daily FreeBSD laptop is called `auryn`, after the medallion from
*The Neverending Story*. This one needed a name from the same book.

Gluckuk is the Night Hob's racing snail -- his actual mount, the thing
he steers. Close enough to a bug to feel right for a device that
talks to something literally named Fluffbug, and it's genuinely about
direction and control, which this device's whole job now is. Looked
at a few other names from the same book first -- Gmork (strong series
pedigree, but he's a hunter, not a navigator) and Ygramul (a swarm of
countless venomous insects merged into one creature -- the most
literally bug-shaped option by far, but also one of the story's
actual monsters, a real tonal mismatch for a companion to a robot
named "Fluffbug").

## Status

Three milestones in, all confirmed working on real hardware, not just
built. Milestones 0 and 1 (pure-C ST7789 driver, USB CDC link) predate
the pivot and the language switch -- kept in git history, no longer
the active path. Milestone 2 is the real one going forward: a full
rewrite in Rust (`embassy-rp`), with the ST7789 driver re-ported and
confirmed working. See `firmware-rs/` for the active firmware and
`firmware/` for the superseded C version, kept for historical
reference.

The robot-control firmware itself (WiFi join, the actual Fluffbug
protocol) hasn't been written yet -- that's next.

## Hardware

- Raspberry Pi Pico 2 W (RP2350) -- the whole device, standalone, no
  host computer involved at all
- Pimoroni Display Pack 2.0 (320x240 ST7789 IPS, 4 buttons, 1 RGB LED)

Everything else from the original cyberdeck plan -- a Pi Zero W,
FreeBSD-on-SBC, a GEM desktop, a battery board sized for a completely
different form factor -- dropped along with the idea that needed them.

## Why FreeBSD (for development, not on the device itself)

My daily driver already is one. The Pico 2 W's own firmware runs
standalone with no OS at all; FreeBSD is just where I cross-compile
it from, same as it always has been.
