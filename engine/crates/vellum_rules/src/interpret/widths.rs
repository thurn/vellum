//! Amounts read outside a resolution at the width their reader stores them in.
//!
//! Implements: none. It reads amounts for the modules that implement rules.

use vellum_card::Amount;

use crate::card::Words;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{AbilityRef, ObjectRef, PendingTrigger, State};
use crate::table::GameTable;

use super::outside_resolution::of_player;
use super::without_resolution;

/// Reads the amount a resolving mana ability makes. The activation keeps its own source
/// and controller even if paying the cost removed the permanent (see CR 113.7a).
pub(crate) fn mana_product_amount<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    source: ObjectRef<L>,
    player: Seat,
    amount: Amount,
    words: Words,
) -> Result<L::Mana, Full> {
    use vellum_kernel::{Number as _, UnsignedNumber as _};

    let subject = PendingTrigger {
        of: AbilityRef {
            source: Some(source),
            controller: player.into(),
            ..AbilityRef::default()
        },
        ..PendingTrigger::default()
    };
    let count = without_resolution(s, t, &subject, Some(words), |scene| scene.amount(amount))?;
    L::Mana::try_from_u64(count.to_u64()).ok_or(Full::here())
}

/// Like [`amount_through`], with the layout's width for counted amounts.
pub(crate) fn counted_amount_through<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    amount: vellum_card::Amount,
    words: Words,
) -> Result<L::Count, Full> {
    counted_amount_for(s, t, slot, s.controller(slot), amount, words)
}

/// [`counted_amount_through`] with `you` in place of the controller of the object in `slot`, for a
/// triggered ability whose source may since have become a card with no owner.
pub(crate) fn counted_amount_for<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    you: Seat,
    amount: vellum_card::Amount,
    words: Words,
) -> Result<L::Count, Full> {
    let subject = of_player(s, t, slot, you);
    without_resolution(s, t, &subject, Some(words), |scene| scene.amount(amount))
}
