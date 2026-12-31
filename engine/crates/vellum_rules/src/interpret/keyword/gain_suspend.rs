//! Giving suspend to a card in exile (see CR 702.62a).
//!
//! The grant is a status of the card (`ObjectMarks::SUSPEND` in its `Memo::Marks`), which ends as
//! the card leaves exile. While it lasts the card has the two triggered abilities of
//! [`vellum_card::designations::SUSPEND`], which the trigger matcher finds for each card in exile
//! with the status (`stack::trigger`).
//!
//! Implements: none. The trigger matcher and the abilities' data carry out suspend.

use vellum_card::{Ability, Objects};
use vellum_kernel::memos::ObjectMarks;

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::state::{State, Zone};
use crate::table::GameTable;

/// [`KeywordEffect::GainSuspend`](vellum_card::KeywordEffect::GainSuspend): "If it doesn't have
/// suspend, it gains suspend", of each card that `objects` names in exile. A copy or a token is no
/// card, so it is in exile only until state-based actions are checked, and gains nothing. The
/// outcome is the cards that gained it.
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
) -> Result<Outcome<L>, Stop> {
    let named = run.scene().objects(objects);
    let game = run.game();
    let mut gained = Bitboard::EMPTY;
    for slot in named.one_per_stack().sorted(|slot| slot) {
        if gain(game.state, game.table, slot)? {
            gained.insert(slot);
        }
    }
    Ok(Outcome::acted_on(run.state(), gained))
}

/// Gives the card in `slot` suspend if it is in exile and doesn't have it. Whether it gained it.
pub(crate) fn gain<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> Result<bool, Full> {
    if s.object(slot).zone() != Zone::Exile || s.card_behind(slot).is_none() {
        return Ok(false);
    }
    let has = s
        .abilities(t, slot)
        .any(|(_, ability)| Ability::is_suspend_trigger(ability));
    if has || s.marks(slot).contains(ObjectMarks::SUSPEND) {
        return Ok(false);
    }
    s.mark(slot, ObjectMarks::SUSPEND)?;
    Ok(true)
}
