// SPDX-License-Identifier: MIT OR Apache-2.0
use super::*;
use booknook_core::model::{Edition, ImportEvidence};

/// A provider's connection check, desk update and file promotion share the
/// same writer lock across independent Desk handles.
pub(crate) fn attach(
    store: &mut Store,
    book_id: &str,
    bytes: &[u8],
    kind: content::ContentKind,
    evidence: Option<ImportEvidence>,
    check: impl FnOnce(&Transaction<'_>) -> Result<()>,
) -> Result<String> {
    let root = &store.root;
    let tx = store
        .connection
        .transaction_with_behavior(TransactionBehavior::Immediate)?;
    recover_locked(root, &tx)?;
    check(&tx)?;
    let mut state = Store::load_from(&tx)?;
    let result = (|| {
        let book = state.books.get_mut(book_id).ok_or_else(|| {
            if evidence.is_some() {
                NativeError::from(booknook_core::Error::NotFound(
                    "Book/edition missing".into(),
                ))
            } else {
                error("Book/edition missing")
            }
        })?;
        let work = begin_work(root)?;
        let asset = content::import(&work, bytes, kind)?;
        // A previously linked EPUB or PDF is reused read-only. Preserve the
        // existing importer's support for shared file/directory links. MOBI
        // repair writes a derivative and must retain its stricter path checks.
        let live = root.join("assets").join(&asset.id);
        let change = if !matches!(kind, content::ContentKind::Mobi6) && live.is_dir() {
            let original = live.join(kind.original_name()).canonicalize()?;
            if !content::file_matches(&original, bytes)?
                || asset.spine.iter().any(|part| !live.join(part).is_file())
            {
                return Err(error("Stored book files do not match this content format"));
            }
            None
        } else {
            plan_asset(
                root,
                &work,
                &asset,
                bytes,
                "Stored MOBI original does not match the imported file",
            )?
        };
        let id = asset.id.clone();
        if !state
            .editions
            .values()
            .any(|e| e.book_id == book_id && e.assets.iter().any(|a| a.id == id))
        {
            let edition_id = format!("{}:content:{}", book_id, asset.sha256);
            book.edition_ids.push(edition_id.clone());
            state.editions.insert(
                edition_id.clone(),
                Edition {
                    id: edition_id,
                    book_id: book_id.to_owned(),
                    identifiers: vec![],
                    language: None,
                    assets: vec![asset],
                },
            );
        }
        if let Some(evidence) = evidence
            && !book.provenance.iter().any(|old| {
                old.digest == evidence.digest
                    && old.source == evidence.source
                    && old.provider_connection_id == evidence.provider_connection_id
            })
        {
            book.provenance.push(evidence);
        }
        let before = state.revision;
        state.revision = before
            .checked_add(1)
            .ok_or_else(|| error("Revision exceeds SQLite range"))?;
        let json = Store::write_revision(&tx, before, &state)?;
        if let Some(change) = change {
            let journal = AttachmentJournal {
                attachment_token: booknook_core::new_id(),
                changes: Plan::from([(id, change)]),
            };
            // One bounded row. If a process dies while retiring the journal,
            // a leftover committed token is replaced by the next attachment.
            tx.execute_batch("CREATE TABLE IF NOT EXISTS asset_attachment_commit (singleton INTEGER PRIMARY KEY CHECK(singleton=1), token TEXT NOT NULL)")?;
            tx.execute("INSERT INTO asset_attachment_commit VALUES(1, ?1) ON CONFLICT(singleton) DO UPDATE SET token=excluded.token", [&journal.attachment_token])?;
            seal_work(root, &work, &journal)?;
            publish(root, &journal.changes)?;
        }
        #[cfg(all(test, unix))]
        tests::interrupt_at("attachment-before-commit");
        tx.commit()?;
        #[cfg(all(test, unix))]
        tests::interrupt_at("attachment-after-commit");
        Ok(json)
    })();
    match (result, recover(store)) {
        (Err(primary), Err(rollback)) => Err(error(&format!(
            "Content attachment failed: {primary}. Asset recovery also failed: {rollback}"
        ))),
        (result, _) => result,
    }
}
