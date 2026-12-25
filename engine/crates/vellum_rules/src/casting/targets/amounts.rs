//! The amounts a target's filter compares a characteristic with
//! ([`vellum_card::StatValue::Amount`]), read as the targets are chosen and again as the ability
//! resolves, and the object that "other than that creature" leaves out.
//!
//! Implements: none. The parent module owns the rules of legal targets.

use vellum_card::{Amount, Objects};
use vellum_kernel::UnsignedNumber as _;

use crate::card::Words;
use crate::ids::Seat;
use crate::interpret::known_mana_value;
use crate::layout::Layout;
use crate::state::{ObjectRef, State, Zone};
use crate::table::GameTable;
use vellum_kernel::static_ability;

/// The number a target filter with `amount` compares with, for the ability of `source` that
/// triggered on `triggered_on`, with `x` the X its entry on the stack carries. An object that has
/// left the battlefield is read as it last existed there (see [CR 608.2h]): "if it's no longer in
/// that zone ... the effect uses the object's last known information." None, which nothing passes,
/// where neither the object nor a row about it is left.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
#[cold]
#[inline(never)]
pub(super) fn compared<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    amount: &Amount,
    you: Seat,
    x: u64,
    source: Option<ObjectRef<L>>,
    triggered_on: Option<ObjectRef<L>>,
) -> Option<u64> {
    if let Amount::ManaSpent(Objects::This) = amount {
        // "Where X is the amount of mana spent to cast this creature": the trigger carries it as
        // its X ([`crate::stack::trigger`]).
        Some(x)
    } else if let Amount::ManaValue(Objects::TriggeredOn) = amount {
        // "With lesser mana value". Jackdaw Savior's ruling: "Use the mana value of that creature
        // as it last existed on the battlefield".
        let that = triggered_on?;
        if s.is_current(that) {
            Some(s.mana_value(t, that.slot))
        } else {
            u64::try_from(known_mana_value(t, s.last_known(that)?)).ok()
        }
    } else if let Amount::Counters(Objects::This, kind) = *amount {
        // "With mana value equal to the number of coin counters on this artifact".
        let this = source?;
        Some(if s.is_current(this) {
            s.counters_of(this.slot, kind).to_u64()
        } else {
            s.last_known(this)?.counters.get(kind).to_u64()
        })
    } else if let Amount::Count(objects) = amount
        && let Some((scope, filter)) = static_ability::graveyard_cards(objects)
    {
        // "The number of permanent cards in your graveyard", of the spell's controller, read
        // as targets are chosen and again on resolution (see CR 608.2b): "Other changes to
        // the game state may cause a target to no longer be legal". A target in that
        // graveyard counts itself, and tokens aren't cards.
        let words = source.map_or(Words::NONE, |this| s.words_of(this.slot));
        u64::try_from(s.graveyard_cards_passing(t, scope, Some(you), filter, &words)).ok()
    } else {
        unreachable!("the definition check refuses another amount on a target")
    }
}

/// Where the object an ability triggered on is, for a target "other than that creature": itself
/// while it is where it was, or the card it became as it moved to a graveyard (see [CR 400.7e]):
/// "Abilities that trigger when an object moves from one zone to another ... can find the new
/// object that it became in the zone it moved to when the ability triggered, if that zone is a
/// public zone." An object that has moved again since is a later one.
///
/// [CR 400.7e]: https://yawgatog.com/resources/magic-rules/#R4007e
#[cold]
#[inline(never)]
pub(super) fn that_object<L: Layout>(
    s: &State<L>,
    triggered_on: Option<ObjectRef<L>>,
) -> Option<L::Slot> {
    let that = triggered_on?;
    let now = s.object(that.slot);
    let became =
        now.zone() == Zone::Graveyard && Some(now.incarnation()) == that.incarnation.checked_add(1);
    (s.is_current(that) || became).then_some(that.slot)
}
