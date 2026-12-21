//! A ticket that owns the repair of a landing an earlier train excluded, while another ticket
//! landed the fix, closes with `ignite close --replaced-by`. Without that option a close would
//! leave the exclusion in force, and every later train would revert the landing again.

use super::nomination::FIX;
use super::*;
use ignite_core::traits::RevertOutcome;
use ignite_store::hub::train::restoration;

impl Fleet {
    /// `ignite close` of `owner` as the hub runs it, committed only when it succeeds.
    pub(super) fn close(&self, owner: &str, replaced_by: Option<&str>) -> ignite_store::Result<()> {
        let mut db = self.db.lock().unwrap();
        let tx = db.transaction().unwrap();
        restoration::close(&tx, &ticket(owner), replaced_by.map(commit).as_ref())?;
        tx.commit().unwrap();
        Ok(())
    }
}

#[test]
fn an_owner_closes_only_by_naming_the_landing_that_repaired_its_deferred_change() {
    let fleet = Fleet::new();
    // As `conflicted`, but TK.2's landing of the fix is recorded, as the hub records every
    // landing, before the second train's cut.
    fleet.defer_and_ship(true);
    fleet.later_cut(FIX, false);
    fleet
        .db
        .lock()
        .unwrap()
        .execute(
            "INSERT INTO tickets(id,title,status,created_at,created_by,updated_at,version,
               landed_at,landed) VALUES ('TK.2','Fix','closed','a','agent','b',1,?2,?1)
             ON CONFLICT(id) DO UPDATE SET landed=excluded.landed,landed_at=excluded.landed_at",
            rusqlite::params![
                serde_json::json!({"commits":[FIX],"files":[],"note":""}).to_string(),
                fleet.linux.clock.now().to_string(),
            ],
        )
        .unwrap();
    fleet.world.git.script_revert(RevertOutcome::Conflict {
        files: vec!["src/a".into()],
    });
    assert!(fleet.local().round(&fleet.linux, 0).is_err());
    let record = fleet.active();
    assert!(record.exclusion_conflict.is_some());

    // A plain close is refused and names the failing check; so are a commit no landing
    // recorded and the deferred landing itself. A ticket that owes nothing closes freely.
    let refusal = fleet.close("TK.1", None).unwrap_err().to_string();
    assert!(refusal.contains("--replaced-by"), "{refusal}");
    assert!(refusal.contains(CUT), "{refusal}");
    assert!(fleet.close("TK.1", Some("abcd999")).is_err());
    assert!(fleet.close("TK.1", Some(CUT)).is_err());
    fleet.close("TK.2", None).unwrap();
    assert_eq!(fleet.active().exclusion_conflict, record.exclusion_conflict);

    // Naming an abbreviation of TK.2's commit makes its landing the replacement, owned by
    // TK.2, and the held train may verify it at once.
    fleet.close("TK.1", Some(&FIX[..6])).unwrap();
    let replaced = fleet.active();
    assert_eq!(replaced.exclusion_conflict, None);
    assert_eq!(replaced.blocked, None);
    {
        let db = fleet.db.lock().unwrap();
        let owed = journal::exclusions(&db).unwrap();
        assert_eq!(owed.len(), 1);
        assert_eq!(owed[0].owner, ticket("TK.2"));
        assert!(restoration::owed(&db, &ticket("TK.1")).unwrap().is_none());
    }

    // The train asks for no exclusion and reruns the original failing check at the head.
    let head = commit(FIX);
    let original = check("a", 'd');
    fleet.world.store(&original.key, Outcome::Pass, "m-1");
    fleet
        .world
        .work
        .set_checks(&head, vec![original.clone(), check("other", 'e')]);
    assert_eq!(fleet.recover(), TipOutcome::TrainChecked);
    assert!(
        fleet
            .world
            .work
            .runs()
            .iter()
            .any(|(_, sha, checks, fresh)| *fresh
                && *sha == head
                && checks.contains(&original.check))
    );
    fleet.peer().verify(&fleet.windows, &head).unwrap();
    let decisions = fleet.decisions();
    assert_eq!(decisions.len(), 1);
    assert_eq!(decisions[0].verified_replacement.as_ref(), Some(&head));
    fleet.ship();
    assert!(
        journal::exclusions(&fleet.db.lock().unwrap())
            .unwrap()
            .is_empty()
    );
}
