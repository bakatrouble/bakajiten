The monorepo's `PKGBUILD` is canonical. After editing it, regenerate
`.SRCINFO` in this directory with `makepkg --printsrcinfo > .SRCINFO`.

If this directory is also the AUR Git checkout, the files are shared:
review and commit `PKGBUILD` and `.SRCINFO` in that checkout, then push
manually. No sync step is needed.

Sync to a separate AUR Git checkout with:

```sh
bash frontends/qtbridge/packaging/archlinux/sync-aur.sh /path/to/aur-checkout
```

The checkout must have a checked-out commit and clean, tracked `PKGBUILD`
and `.SRCINFO` files. The helper leaves other files alone and does not
commit or push. Review its diff and publish from the AUR checkout manually.
