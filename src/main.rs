//! sigmaos-zfs — SigmaOS ZFS dataset and snapshot manager CLI.
//!
//! Wraps `zfs`/`zpool` with SigmaOS-native commands for datasets,
//! snapshots, and rollback.

use sigmaos_zfs::{parse_snapshot, snapshot_name, valid_dataset_name};
use std::env;
use std::path::PathBuf;
use std::process::{exit, Command};

fn which(prog: &str) -> Option<PathBuf> {
    let path = env::var_os("PATH")?;
    for dir in env::split_paths(&path) {
        let cand = dir.join(prog);
        if cand.is_file() {
            return Some(cand);
        }
    }
    None
}

fn check_zfs() {
    if which("zfs").is_none() {
        eprintln!("[zfs] zfs is not installed\nInstall with: sudo pacman -S zfs-utils");
        exit(1);
    }
}

/// Run `zfs <args>` and return success status.
fn run_zfs(args: &[&str]) -> bool {
    match Command::new("zfs").args(args).status() {
        Ok(s) => s.success(),
        Err(e) => {
            eprintln!("[zfs] failed to run zfs: {e}");
            false
        }
    }
}

fn run_zpool(args: &[&str]) -> bool {
    match Command::new("zpool").args(args).status() {
        Ok(s) => s.success(),
        Err(e) => {
            eprintln!("[zfs] failed to run zpool: {e}");
            false
        }
    }
}

fn require_dataset(name: &str) -> &str {
    if !valid_dataset_name(name) {
        eprintln!("[zfs] invalid dataset name: {name}");
        exit(2);
    }
    name
}

fn cmd_list() {
    // tab-separated: name used avail refer mountpoint
    let out = Command::new("zfs")
        .args(["list", "-o", "name,used,avail,refer,mountpoint", "-H"])
        .output();
    match out {
        Ok(o) => {
            for line in String::from_utf8_lossy(&o.stdout).lines() {
                let cols: Vec<&str> = line.split('\t').collect();
                if cols.len() >= 5 {
                    println!(
                        "{:<40} {:>8} {:>8} {:>8} {}",
                        cols[0], cols[1], cols[2], cols[3], cols[4]
                    );
                }
            }
        }
        Err(e) => {
            eprintln!("[zfs] zfs list failed: {e}");
            exit(1);
        }
    }
}

fn cmd_create(ds: &str) {
    let ds = require_dataset(ds);
    if run_zfs(&["create", ds]) {
        println!("[zfs] created {ds}");
    } else {
        eprintln!("[zfs] failed to create {ds}");
        exit(1);
    }
}

fn cmd_destroy(ds: &str, recursive: bool) {
    let ds = require_dataset(ds);
    let mut args = vec!["destroy"];
    if recursive {
        args.push("-r");
    }
    args.push(ds);
    if run_zfs(&args) {
        println!("[zfs] destroyed {ds}");
    } else {
        eprintln!("[zfs] failed to destroy {ds}");
        exit(1);
    }
}

fn cmd_snapshot(ds: &str, name: Option<&str>) {
    let ds = require_dataset(ds);
    let stamp = Command::new("date")
        .args(["+%Y%m%d-%H%M%S"])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|_| "manual".into());
    let default_name = snapshot_name(&stamp);
    let snap = name.unwrap_or(&default_name);
    let full = format!("{ds}@{snap}");
    if run_zfs(&["snapshot", &full]) {
        println!("[zfs] created {full}");
    } else {
        eprintln!("[zfs] failed to snapshot {ds}");
        exit(1);
    }
}

fn cmd_snaps(ds: &str) {
    let ds = require_dataset(ds);
    if run_zfs(&[
        "list",
        "-t",
        "snapshot",
        "-r",
        "-o",
        "name,used,refer,creation",
        "-H",
        ds,
    ]) {
        // -H output already printed by zfs itself
    } else {
        eprintln!("[zfs] no snapshots found for {ds}");
        exit(1);
    }
}

fn cmd_rollback(snap: &str) {
    let s = parse_snapshot(snap).unwrap_or_else(|| {
        eprintln!("[zfs] invalid snapshot: {snap} (expected dataset@name)");
        exit(2);
    });
    println!(
        "[zfs] rolling back {} to {}@{}",
        s.dataset, s.dataset, s.name
    );
    if run_zfs(&["rollback", "-r", snap]) {
        println!("[zfs] rollback complete");
    } else {
        eprintln!("[zfs] rollback failed");
        exit(1);
    }
}

fn cmd_destroy_snap(snap: &str) {
    if parse_snapshot(snap).is_none() {
        eprintln!("[zfs] invalid snapshot: {snap} (expected dataset@name)");
        exit(2);
    }
    if run_zfs(&["destroy", snap]) {
        println!("[zfs] destroyed {snap}");
    } else {
        eprintln!("[zfs] failed to destroy {snap}");
        exit(1);
    }
}

fn cmd_status() {
    if !run_zpool(&["status"]) {
        eprintln!("[zfs] zpool status failed");
        exit(1);
    }
}

fn cmd_list_pools() {
    if !run_zpool(&["list"]) {
        eprintln!("[zfs] zpool list failed");
        exit(1);
    }
}

fn usage() -> ! {
    println!(
        "sigmaos-zfs — SigmaOS ZFS dataset and snapshot manager\n\
         \n\
         Usage: sigmaos-zfs <command> [args...]\n\
         \n\
         Commands:\n\
         \x20 list                     List datasets\n\
         \x20 create <dataset>         Create a dataset\n\
         \x20 destroy <dataset> [-r]   Destroy a dataset (-r recursive)\n\
         \x20 snap <dataset> [name]    Create a snapshot (default: sigmaos-<timestamp>)\n\
         \x20 snaps <dataset>          List snapshots of a dataset\n\
         \x20 rollback <ds@snap>       Roll back a dataset to a snapshot\n\
         \x20 destroy-snap <ds@snap>   Destroy a snapshot\n\
         \x20 pools                    List ZFS pools\n\
         \x20 status                   Show pool status\n\
         \x20 --help, -h               Show this help\n\
         \n\
         Examples:\n\
         \x20 sigmaos-zfs snap tank/home\n\
         \x20 sigmaos-zfs snaps tank/home\n\
         \x20 sigmaos-zfs rollback tank/home@sigmaos-20240101-120000"
    );
    exit(0);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || args[0] == "help" || args[0] == "--help" || args[0] == "-h" {
        usage();
    }
    let cmd = args[0].as_str();
    let rest = &args[1..];

    check_zfs();

    match cmd {
        "list" => cmd_list(),
        "create" => {
            let ds = rest.first().unwrap_or_else(|| {
                eprintln!("[zfs] create requires a dataset");
                exit(2);
            });
            cmd_create(ds);
        }
        "destroy" => {
            let mut ds = None;
            let mut recursive = false;
            for a in rest {
                match a.as_str() {
                    "-r" | "--recursive" => recursive = true,
                    other => ds = Some(other),
                }
            }
            let ds = ds.unwrap_or_else(|| {
                eprintln!("[zfs] destroy requires a dataset");
                exit(2);
            });
            cmd_destroy(ds, recursive);
        }
        "snap" | "snapshot" => {
            let ds = rest.first().unwrap_or_else(|| {
                eprintln!("[zfs] snap requires a dataset");
                exit(2);
            });
            cmd_snapshot(ds, rest.get(1).map(|s| s.as_str()));
        }
        "snaps" => {
            let ds = rest.first().unwrap_or_else(|| {
                eprintln!("[zfs] snaps requires a dataset");
                exit(2);
            });
            cmd_snaps(ds);
        }
        "rollback" => {
            let snap = rest.first().unwrap_or_else(|| {
                eprintln!("[zfs] rollback requires dataset@snapshot");
                exit(2);
            });
            cmd_rollback(snap);
        }
        "destroy-snap" => {
            let snap = rest.first().unwrap_or_else(|| {
                eprintln!("[zfs] destroy-snap requires dataset@snapshot");
                exit(2);
            });
            cmd_destroy_snap(snap);
        }
        "pools" => cmd_list_pools(),
        "status" => cmd_status(),
        other => {
            eprintln!("[zfs] unknown command: {other}");
            exit(2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn which_finds_common_tools() {
        assert!(which("sh").is_some() || which("bash").is_some());
        assert!(which("definitely-not-a-real-binary-xyz").is_none());
    }
}
