# Vendored winit

This is the crates.io release of winit 0.30.13, licensed under Apache-2.0
as in `LICENSE`. It is patched to support `xdg-toplevel-icon-v1` on Wayland.

The icon implementation is a backport of rust-windowing/winit PR 4288,
adapted from anomalyco/rune commit 91984f3c713c8e841d8328c120fc5c791700fc4c.
It rejects non-square and oversized buffers and uses native-endian ARGB.
On compositors without the protocol, the existing application-ID fallback
is unchanged.
