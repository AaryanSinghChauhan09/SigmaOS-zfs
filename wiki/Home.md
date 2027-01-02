# SigmaOS-zfs

ZFS dataset and snapshot manager — SigmaOS-native wrapper around zfs/zpool for datasets, snapshots, and rollback.

**Status:** Stable · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `zfs_manager`
- **Depends on:** none declared
- **Test evidence:** `cargo test --offline`
- **Next milestone:** send/recv replication helpers

## Overview

ZFS dataset and snapshot manager for SigmaOS — a Rust CLI wrapping
`zfs`/`zpool` with SigmaOS-native commands for datasets, snapshots,
and rollback.

- **Category:** Filesystems
- **Engine:** filesystem
- **Language:** Rust

## Commands

```sh
sigmaos-zfs list                     List datasets (name/used/avail/refer/mountpoint)
sigmaos-zfs create <dataset>         Create a dataset
sigmaos-zfs destroy <dataset> [-r]   Destroy a dataset (-r recursive)
sigmaos-zfs snap <dataset> [name]    Create a snapshot (default: sigmaos-<timestamp>)
sigmaos-zfs snaps <dataset>          List snapshots of a dataset
sigmaos-zfs rollback <ds@snap>       Roll back a dataset to a snapshot
sigmaos-zfs destroy-snap <ds@snap>   Destroy a snapshot
sigmaos-zfs pools                    List ZFS pools
sigmaos-zfs status                   Show pool status
```

## Behavior

- Dataset names are validated (`pool/dataset` components, no `@`,
  no `..`, no empty segments) before touching `zfs`.
- Snapshots default to `sigmaos-YYYYMMDD-HHMMSS` names.
- Requires `zfs-utils` on the system; exits `1` with install hint when
  `zfs` is absent, `2` on usage errors.

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

Part of the SigmaOS multi-repository component ecosystem.

## What's next

- Declared next milestone: send/recv replication helpers
- Regression-watch: keep parity audits green, respond to fleet issues, and document behavior changes in `wiki/`.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-zfs-progs](https://github.com/AaryanSinghChauhan09/SigmaOS-zfs-progs) - Low-level zpool/zfs wrapper
- [SigmaOS-zfs-snapshots](https://github.com/AaryanSinghChauhan09/SigmaOS-zfs-snapshots) - Snapshot scheduling
- [SigmaOS-btrfs-subvols](https://github.com/AaryanSinghChauhan09/SigmaOS-btrfs-subvols) - Btrfs subvolume manager
- [SigmaOS-fs-admin](https://github.com/AaryanSinghChauhan09/SigmaOS-fs-admin) - Filesystem management

## Links

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-zfs)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
