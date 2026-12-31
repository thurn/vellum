//! The amounts a target's filter compares a characteristic with
//! ([`vellum_card::StatValue::Amount`]), read as the targets are chosen and again as the ability
//! resolves, and the object that "other than that creature" leaves out.
//!
//! Implements: none. The parent module owns the rules of legal targets.

use vellum_card::{Amount, Objects, PaidAmount, Players};
use vellum_kernel::{Number as _, UnsignedNumber as _};

use crate::card::Words;
use crate::filter::Evaluate;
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
    if let Amount::Paid(PaidAmount::ManaSpent(Objects::This) | PaidAmount::ColorsSpent) = amount {
        // "Where X is the amount of mana spent to cast this creature" or "the number of colors of
        // mana spent to cast this creature": the trigger carries it as its X
        // ([`crate::stack::trigger`]).
        Some(x)
    } else if let Amount::ManaValue(Objects::TriggeredOn | Objects::Carried) = amount {
        // "With lesser mana value" or "than that spell": the one object a reflexive or delayed
        // ability carries is the one it names as triggered on. Jackdaw Savior's ruling: "Use
        // the mana value of that creature as it last existed on the battlefield".
        mana_value_of(s, t, triggered_on?)
    } else if let Amount::WerePermanents(_) = amount {
        // Counted as the permanent left, which the trigger carries as its X.
        Some(x)
    } else if let Amount::PlayersAttacked = amount {
        // Counted as attackers were declared, which the trigger carries as its X.
        Some(x)
    } else if let Amount::Carried = amount {
        // A number settled as a reflexive or delayed ability was made (see CR 608.2h), which
        // its entry carries as its X.
        Some(x)
    } else if let Amount::Power(Objects::Carried) = amount {
        // "The amassed Army's power", as it last existed once it has left (see CR 608.2h). One
        // below zero goes through as its two's complement, which the filter reads back as signed.
        let that = triggered_on?;
        let power = if s.is_current(that) {
            s.power(t, that.slot).to_i64()
        } else {
            s.last_known(that)?.derived.power.to_i64()
        };
        Some(power.cast_unsigned())
    } else if let Amount::Toughness(Objects::This) = amount {
        // "Less than this creature's toughness".
        toughness_of(s, t, source?)
    } else if let Amount::Toughness(Objects::TriggeredOn) = amount {
        // "With lesser toughness" than the creature that died.
        toughness_of(s, t, triggered_on?)
    } else if let Amount::Life(Players::You) = amount {
        // "Your life total", of the player who controls the spell or the copy of it, read as
        // targets are chosen and again on resolution (see CR 608.2b). A negative total goes
        // through as its two's complement, which the filter reads back as signed.
        Some(s.player(you).life().to_i64().cast_unsigned())
    } else if let Amount::HighestNotedInDraft(card) = amount {
        // "The highest number you noted", of the player who controls the ability as it is read,
        // 0 for one who drafted no such card.
        Some(t.draft_notes(you, card).highest.into())
    } else if let Amount::Tally(Players::You, tally, span) = *amount {
        // "The amount of life you lost this turn", of the ability's controller, read as targets
        // are chosen and again on resolution (see CR 608.2b).
        u64::try_from(s.tallied(t, tally, span, you)).ok()
    } else if let Amount::Counters(Objects::This, kind) = *amount {
        // "With mana value equal to the number of coin counters on this artifact".
        let this = source?;
        Some(if s.is_current(this) {
            s.counters_of(this.slot, kind).to_u64()
        } else {
            s.last_known(this)?.counters.get(kind).to_u64()
        })
    } else if let Amount::AllCounters(Objects::TriggeredOn) = amount {
        // "Less than or equal to the number of counters on that creature": those of every kind that
        // the creature had as it last existed on the battlefield (see CR 608.2h).
        let that = triggered_on?;
        Some(if s.is_current(that) {
            s.counters(that.slot).total().to_u64()
        } else {
            s.last_known(that)?.counters.total().to_u64()
        })
    } else if let Amount::Counters(Objects::TriggeredOn, kind) = *amount {
        let that = triggered_on?;
        Some(if s.is_current(that) {
            s.counters_of(that.slot, kind).to_u64()
        } else {
            s.last_known(that)?.counters.get(kind).to_u64()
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
    } else if let Amount::Count(Objects::All { filter, .. }) = *amount {
        // "The number of lands you control", of the ability's controller, read as targets are
        // chosen and again on resolution (see CR 608.2b).
        let words = source.map_or(Words::NONE, |this| s.words_of(this.slot));
        let permanents = s.permanents().slots();
        Some(s.count_objects(filter.select(s, t, permanents, you, &words)))
    } else if let Amount::AllCounters(Objects::All { filter, .. }) = *amount {
        // "The number of counters among permanents you control", of every kind (see CR 122.1),
        // read as targets are chosen and again on resolution (see CR 608.2b).
        let words = source.map_or(Words::NONE, |this| s.words_of(this.slot));
        let permanents = s.permanents().slots();
        let among = filter.select(s, t, permanents, you, &words);
        // Each token of a stack has the slot's counters.
        Some(among.fold(0u64, |total, slot| {
            let each = s.counters(slot).total().to_u64();
            total.saturating_add(each.saturating_mul(s.multiplicity(slot)))
        }))
    } else {
        unreachable!("the definition check refuses another amount on a target")
    }
}

/// The toughness of `that`, as it last existed once it has left (see CR 608.2h). Nothing is
/// below a negative toughness.
fn toughness_of<L: Layout>(s: &State<L>, t: &GameTable, that: ObjectRef<L>) -> Option<u64> {
    let toughness = if s.is_current(that) {
        s.toughness(t, that.slot).to_i64()
    } else {
        s.last_known(that)?.derived.toughness.to_i64()
    };
    u64::try_from(toughness).ok()
}

/// The mana value of `that`, or of what it was as it left: a spell from the row kept as it left
/// the stack, with the X it was cast for, a permanent from its last-known row (see CR 608.2h).
pub(super) fn mana_value_of<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    that: ObjectRef<L>,
) -> Option<u64> {
    if s.is_current(that) {
        return Some(s.mana_value(t, that.slot));
    }
    if let Some(spell) = s.departed_spell(that) {
        return Some(vellum_kernel::query::spell_mana_value(t, &spell.entry));
    }
    u64::try_from(known_mana_value(t, s.last_known(that)?)).ok()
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
