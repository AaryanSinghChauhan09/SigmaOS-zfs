#![forbid(unsafe_code)]

// SPDX-License-Identifier: GPL-3.0-or-later
//! sigmaos-zfs — SigmaOS ZFS dataset and snapshot manager.
//!
//! High-level wrapper around `zfs`/`zpool` with SigmaOS-native commands
//! for datasets, snapshots, and rollback — inspired by the ZFS
//! workflow on Arch (zfs-utils / zfs-dkms).
//!
//! Exit statuses: 0 success, 1 failure, 2 usage error.

/// A parsed `zfs list` row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dataset {
    pub name: String,
    pub used: String,
    pub avail: String,
    pub refer: String,
    pub mountpoint: String,
}

/// A parsed snapshot name (`dataset@snapshot`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    pub dataset: String,
    pub name: String,
}

impl Snapshot {
    /// Full `dataset@name` identifier.
    pub fn full(&self) -> String {
        format!("{}@{}", self.dataset, self.name)
    }
}

/// Validate a dataset name: `pool`, `pool/dataset`, optionally with
/// nested components; no `@`, no leading/trailing/double slashes.
pub fn valid_dataset_name(name: &str) -> bool {
    if name.is_empty() || name.starts_with('/') || name.ends_with('/') {
        return false;
    }
    if name.contains('@') || name.contains("..") {
        return false;
    }
    name.split('/').all(|c| {
        !c.is_empty()
            && c.chars()
                .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.' | ':'))
    })
}

/// Split `dataset@snapshot` into parts. Returns None without `@`.
pub fn parse_snapshot(snap: &str) -> Option<Snapshot> {
    let (dataset, name) = snap.split_once('@')?;
    if dataset.is_empty() || name.is_empty() {
        return None;
    }
    Some(Snapshot {
        dataset: dataset.to_string(),
        name: name.to_string(),
    })
}

/// Generate a timestamped snapshot name: `sigmaos-YYYYMMDD-HHMMSS`.
pub fn snapshot_name(now: &str) -> String {
    format!("sigmaos-{now}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dataset_name_validation() {
        assert!(valid_dataset_name("tank"));
        assert!(valid_dataset_name("tank/home/user"));
        assert!(valid_dataset_name("tank/data-2024_v2.1"));
        assert!(!valid_dataset_name(""));
        assert!(!valid_dataset_name("/tank"));
        assert!(!valid_dataset_name("tank/"));
        assert!(!valid_dataset_name("tank//home"));
        assert!(!valid_dataset_name("tank@snap"));
        assert!(!valid_dataset_name("tank/../etc"));
        assert!(!valid_dataset_name("tank/home dir"));
    }

    #[test]
    fn snapshot_parse_roundtrip() {
        let s = parse_snapshot("tank/home@sigmaos-20240101").unwrap();
        assert_eq!(s.dataset, "tank/home");
        assert_eq!(s.name, "sigmaos-20240101");
        assert_eq!(s.full(), "tank/home@sigmaos-20240101");
        assert!(parse_snapshot("tank/home").is_none());
        assert!(parse_snapshot("@snap").is_none());
        assert!(parse_snapshot("tank@").is_none());
    }

    #[test]
    fn snapshot_name_format() {
        assert_eq!(snapshot_name("20240101-120000"), "sigmaos-20240101-120000");
    }

    #[test]
    fn dataset_allows_colon_and_dot_chars() {
        // Arrange / Act / Assert
        assert!(valid_dataset_name("tank/v1.2:data"));
        assert!(valid_dataset_name("tank/a-b_c.d"));
    }

    #[test]
    fn dataset_rejects_leading_trailing_slash() {
        // Arrange / Act / Assert
        assert!(!valid_dataset_name("/tank"));
        assert!(!valid_dataset_name("tank/"));
    }

    #[test]
    fn snapshot_full_roundtrip_consistency() {
        // Arrange
        let s = parse_snapshot("tank/data@snap1").unwrap();
        // Act / Assert
        assert_eq!(s.full(), "tank/data@snap1");
        assert_eq!(parse_snapshot(&s.full()).unwrap(), s);
    }

    #[test]
    fn dataset_struct_fields_preserved() {
        // Arrange
        let d = Dataset {
            name: "tank".into(),
            used: "1G".into(),
            avail: "9G".into(),
            refer: "-".into(),
            mountpoint: "/tank".into(),
        };
        // Act / Assert
        assert_eq!(d.name, "tank");
        assert_eq!(d.mountpoint, "/tank");
    }
}
