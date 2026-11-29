// SPDX-License-Identifier: MIT OR Apache-2.0
use super::*;
use std::{cell::RefCell, path::Path};

struct RestoreAtRead {
    boundary: &'static str,
    writer: Desk,
    backup: String,
}

thread_local! {
    static RESTORE: RefCell<Option<RestoreAtRead>> = const { RefCell::new(None) };
}

// The other SQLite handle commits a complete restore synchronously at the chosen
// SELECT boundary. No sleeps, scheduling assumptions or shared test-process state.
pub(crate) fn after_read(boundary: &str) {
    let restore = RESTORE.with_borrow_mut(|slot| {
        if slot.as_ref().is_some_and(|r| r.boundary == boundary) {
            slot.take()
        } else {
            None
        }
    });
    if let Some(restore) = restore {
        restore.writer.restore_archive(restore.backup).unwrap();
    }
}

fn open(path: &Path) -> Desk {
    Desk::new(path.to_str().unwrap().into()).unwrap()
}

fn export(desk: &Desk, path: &Path) -> crate::PortableArchive {
    desk.export_archive(path.to_str().unwrap().into()).unwrap();
    booknook_core::portable_archive::parse(&std::fs::read(path).unwrap()).unwrap()
}

#[test]
fn portable_export_snapshot_after_library_read() {
    check_snapshot("library");
}

#[test]
fn portable_export_snapshot_between_social_tables() {
    check_snapshot("social");
}

fn counts(archive: &crate::PortableArchive) -> (usize, u64, usize, usize, usize) {
    let social = archive.social.as_ref().unwrap();
    (
        archive.state.books.len(),
        social["state"]["revision"].as_u64().unwrap(),
        social["bindings"].as_array().unwrap().len(),
        social["binding_history"].as_array().unwrap().len(),
        social["pending"].as_array().unwrap().len(),
    )
}

fn check_snapshot(boundary: &'static str) {
    let root = std::env::temp_dir().join(format!("booknook-export-{}", booknook_core::new_id()));
    let donor = open(&root.join("donor"));
    donor
        .execute(r#"{"op":"add_book","title":"Synthetic book","author":"Fixture","at":1}"#.into())
        .unwrap();
    donor
        .social_local(r#"{"op":"set_subjects","subjects":["fiction"]}"#.into())
        .unwrap();
    let keys = Keys::parse(&"03".repeat(32)).unwrap();
    let (document, policy) = super::tests::approved_binding(&keys, 1, 100);
    store_binding(&donor.lock().unwrap().connection, &document, &policy, 100).unwrap();
    let event = EventBuilder::new(Kind::Custom(30078), "Synthetic pending event")
        .custom_created_at(Timestamp::from(100))
        .finalize(&keys)
        .unwrap();
    donor
        .lock()
        .unwrap()
        .connection
        .execute(
            "INSERT INTO social_pending VALUES(?1,?2,'Awaiting history')",
            params![event.id.to_hex(), event.as_json()],
        )
        .unwrap();
    let backup = root.join("donor.json");
    let committed = export(&donor, &backup);
    assert_eq!(counts(&committed), (1, 1, 1, 1, 1));

    let target = root.join(boundary);
    let reader = open(&target);
    let path = target.join("export.json");
    let before = export(&reader, &path);
    let writer = open(&target);
    RESTORE.set(Some(RestoreAtRead {
        boundary,
        writer,
        backup: backup.to_str().unwrap().into(),
    }));
    let during = export(&reader, &path);
    assert!(RESTORE.with_borrow(Option::is_none), "barrier did not run");
    let after = export(&reader, &path);
    drop(reader);
    drop(donor);
    std::fs::remove_dir_all(root).unwrap();

    assert_eq!(counts(&before), (0, 0, 0, 0, 0));
    assert_eq!(after.state, committed.state);
    assert_eq!(after.social, committed.social);
    assert_eq!(counts(&during), counts(&before), "snapshot at {boundary}");
    assert_eq!(during.state, before.state);
    assert_eq!(during.social, before.social);
}
