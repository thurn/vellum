//! What an activated ability's cost took, recorded as the cost is paid, and the prompts of
//! saddle's and station's costs.
//!
//! Implements: none. Pays the parts the parent module declares, for effects that read them.

use vellum_card::{Amount, Filter, Node, PaidAmount, Words};
use vellum_kernel::Number as _;
use vellum_kernel::filter::Evaluate as _;

use crate::bitboard::Bitboard;
use crate::card::{AbilityKind, CastingOption, CostAction, CostPart, Measure, Purpose};
use crate::fixed::Full;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::{CastStep, Casting, StackEntry, StackItem, State};
use crate::table::{Capability, GameTable};

/// What a player is asked as they pay a keyword ability's cost whose shape another keyword's
/// shares: saddle's is crew's (see CR 702.171a), and station's (see CR 702.184a) taps one
/// creature, which any other cost would ask as a plain choice.
pub(super) fn keyword_purpose<L: Layout>(t: &GameTable, entry: &StackEntry<L>) -> Option<Purpose> {
    let ability = entry.ability_in(t)?;
    if ability.saddle_value().is_some() {
        Some(Purpose::Saddle)
    } else if ability.is_station() {
        Some(Purpose::Station)
    } else {
        None
    }
}

/// The action and number of the part of the spell's printed alternative cost that the casting
/// `c` of `entry` is choosing objects for, as Daze returns one Island (see CR 118.9). `None` for
/// an additional cost, an ability's cost (ninjutsu) and a keyword's (sneak).
#[allow(clippy::disallowed_methods, reason = "the face being cast")]
pub(crate) fn printed_alternative_paid<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    c: &Casting<L>,
) -> Option<(CostAction, Measure)> {
    let (CastStep::Objects(paying), StackItem::Spell { card, face, .. }) = (c.step, entry.item)
    else {
        return None;
    };
    let part @ CostPart::Chosen(action, chosen) = super::part_at(s, t, entry, paying.part)? else {
        return None;
    };
    (t.def(card).face(face).casting.iter())
        .any(|option| {
            matches!(option, CastingOption::Alternative { parts, .. }
                if parts.iter().any(|own| std::ptr::eq(own, part)))
        })
        .then_some((*action, chosen.measure))
}

/// Whether the casting `c` of `entry` is choosing the permanent whose sacrifice pays for bargain
/// (see CR 702.166a) or casualty (see CR 702.153a), which its player chose to pay, rather than one
/// that another cost of the spell sacrifices.
pub(crate) fn pays_offered_sacrifice<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    c: &Casting<L>,
) -> bool {
    use vellum_card::cost::{BARGAIN_PARTS, CASUALTY_PARTS};
    let CastStep::Objects(paying) = c.step else {
        return false;
    };
    super::part_at(s, t, entry, paying.part).is_some_and(|part| {
        std::ptr::eq(part, &raw const BARGAIN_PARTS[0])
            || is_casualty_x(part)
            || (CASUALTY_PARTS.iter()).any(|parts| std::ptr::eq(part, &raw const parts[0]))
    })
}

/// Whether `part` is casualty X's sacrifice (see CR 702.153a).
fn is_casualty_x(part: &CostPart) -> bool {
    std::ptr::eq(part, &raw const vellum_card::cost::CASUALTY_X_PARTS[0])
}

/// X of the casualty X paid for the spell that `entry` is: the power of the creature sacrificed as
/// it last was on the battlefield (see [CR 608.2h]): "the effect uses the object's last known
/// information." X is never less than 0 (see CR 107.1b).
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
#[cold]
#[inline(never)]
pub(in crate::casting) fn casualty_x<L: Layout>(
    s: &State<L>,
    entry: &StackEntry<L>,
) -> Result<L::Count, Full> {
    let power = (entry.paid())
        .and_then(|creature| s.last_known(creature))
        .map_or(0, |row| row.derived.power.to_i64());
    L::Count::try_from_u64(u64::try_from(power).unwrap_or(0)).ok_or_else(Full::here)
}

/// Whether the spell or activated ability that `entry` is asks for the total power of what its cost
/// sacrificed ([`PaidAmount::TotalPowerPaid`]), rather than for how many permanents that was. The card table allows
/// only one of the two (`vellum_kernel`'s `payable`).
#[cold]
#[inline(never)]
#[allow(clippy::disallowed_methods, reason = "reads the face being cast")]
pub(super) fn reads_total_power<L: Layout>(t: &GameTable, entry: &StackEntry<L>) -> bool {
    let abilities = match entry.item {
        StackItem::Spell { card, face, .. } => t.def(card).face(face).abilities,
        StackItem::Activated { .. } => entry.ability_in(t).map_or(&[][..], core::slice::from_ref),
        StackItem::Triggered { .. } => return false,
    };
    let mut reads = false;
    for ability in abilities {
        ability.walk(&mut |node| {
            reads |= matches!(node, Node::Amount(Amount::Paid(PaidAmount::TotalPowerPaid)));
        });
    }
    reads
}

/// The total power of `chosen`, the permanents that a spell's additional cost is about to
/// sacrifice together, for its effect to read once they are gone
/// ([`vellum_card::PaidAmount::TotalPowerPaid`]). Each has its power as it last is on the battlefield
/// (see CR 608.2h), so one that raises the others' power counts for all of them. A creature whose
/// power is negative lowers the total, which is never less than 0 (see CR 107.1b).
#[cold]
#[inline(never)]
pub(super) fn sacrificed_power<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    chosen: Bitboard<L::Slot>,
) -> Result<u64, Full> {
    crate::continuous::layers::refresh(s, t, sink)?;
    // A stack of identical tokens is that many creatures, each with the power.
    let total = s.each_token(chosen).fold(0i64, |sum, slot, tokens| {
        let tokens = i64::try_from(tokens).unwrap_or(i64::MAX);
        sum.saturating_add(s.power(t, slot).to_i64().saturating_mul(tokens))
    });
    Ok(u64::try_from(total).unwrap_or(0))
}

/// The total mana value of `chosen`, the cards that a spell's additional cost is about to discard
/// together ("discard X cards"), for its effect to read once they are gone
/// ([`vellum_card::Amount::ManaValue`] of [`vellum_card::Objects::Paid`]). It is what they are in
/// the hand, wherever each goes from there: madness may exile one (see CR 702.35a). An {X} in a
/// card's own cost is 0 there (see [CR 202.3e]): "When calculating the mana value of an object
/// with an {X} in its mana cost, X is treated as 0 while the object is not on the stack".
///
/// [CR 202.3e]: https://yawgatog.com/resources/magic-rules/#R2023e
#[cold]
#[inline(never)]
pub(super) fn discarded_mana_value<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    chosen: Bitboard<L::Slot>,
) -> u64 {
    s.each_token(chosen).sum(|slot| s.mana_value(t, slot))
}

/// Whether the stack keeps what the part of `entry`'s cost that does `action` took
/// ([`vellum_card::Objects::Paid`]). An activated ability keeps it where its effect reads it,
/// which the card table allows only of an ability whose cost has one chosen part, of one object
/// (`vellum_kernel`'s `payable::keeps_paid_object`) or of several it taps. Every spell keeps the permanent it
/// returned to its owner's hand, since the permanent it becomes may enter as a copy of a card
/// that reads it. It keeps what its cost chose too ([`CostAction::Choose`]), and the permanent
/// its own additional cost `part` sacrificed, or the card it discarded, exiled or revealed, where
/// its effect reads it, as "If the sacrificed permanent was a Vehicle", "If the discarded card
/// wasn't a land card", "damage equal to the exiled card's power" and "less than or equal to the
/// revealed card's power" do. A permanent spell keeps the card its kicker discarded where the
/// permanent enters with counters for its mana value
/// ([`vellum_card::Face::discard_counted_as_it_enters`]). The part of a keyword, such as bargain's
/// sacrifice, is none that an effect names, but casualty X's, whose copy reads the power of what
/// it sacrificed ([`casualty_x`]). Of any number of permanents that a spell sacrificed it keeps
/// how many, or their total power ([`reads_total_power`]), of any number that it tapped how many,
/// and of the X
/// cards that it discarded the total mana value ([`discarded_mana_value`]).
#[inline]
#[allow(clippy::disallowed_methods, reason = "reads the face being cast")]
pub(in crate::casting) fn keeps_paid<L: Layout>(
    t: &GameTable,
    entry: &StackEntry<L>,
    action: CostAction,
    part: Option<&'static CostPart>,
) -> bool {
    t.can(Capability::ReadsPaid)
        && match entry.item {
            StackItem::Spell { card, face, .. } => {
                matches!(
                    action,
                    CostAction::ReturnToHand | CostAction::BeamUp { .. } | CostAction::Choose
                ) || part.is_some_and(is_casualty_x)
                    || (action == CostAction::Discard
                        && (t.def(card).face(face).discard_counted_as_it_enters())
                            .is_some_and(|own| part.is_some_and(|part| std::ptr::eq(own, part))))
                    || matches!(
                        action,
                        CostAction::Sacrifice
                            | CostAction::Discard
                            | CostAction::Exile
                            | CostAction::Tap
                            | CostAction::Reveal
                    ) && {
                        let face = t.def(card).face(face);
                        (face.additional_cost.iter())
                            .any(|own| part.is_some_and(|part| std::ptr::eq(own, part)))
                            && (face.abilities.iter())
                                .any(|a| a.kind() == AbilityKind::Spell && a.names_paid())
                    }
            }
            StackItem::Activated { .. } => entry
                .ability_in(t)
                .is_some_and(vellum_card::Ability::names_paid),
            StackItem::Triggered { .. } => false,
        }
}

/// Records on the spell or ability being cast or activated the one object its cost chose,
/// before the cost does its action to it, or, for a card the cost exiles, once it is in exile as a
/// new object (see [CR 608.2k]): "If an ability's effect refers to a specific
/// untargeted object that has been previously referred to by that ability's cost or trigger
/// condition, it still affects that object even if the object has changed characteristics."
/// A permanent about to be sacrificed or returned to a hand keeps its last-known information,
/// which its effect reads once it is gone (see CR 608.2h). A card about to be discarded or exiled, and one
/// chosen where it lies, keeps it as it moves (`State::record_departing_sources`). Of several
/// permanents that an activated ability's cost taps, each is recorded where the effect reads each
/// of them ([`State::record_paid_group`]).
///
/// [CR 608.2k]: https://yawgatog.com/resources/magic-rules/#R6082k
#[cold]
#[inline(never)]
pub(in crate::casting) fn record_paid<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    action: CostAction,
    chosen: Bitboard<L::Slot>,
) -> Result<(), Full> {
    // "Sacrifice up to three permanents": each is kept as it last was on the battlefield (see
    // CR 608.2h), one as much as several.
    if action == CostAction::Sacrifice
        && (super::top(s).ability_in(t))
            .is_some_and(|ability| ability.cost().sacrifices_up_to() && ability.reads_each_paid())
    {
        crate::continuous::layers::refresh(s, t, sink)?;
        let mut permanents = s.permanents_in(chosen);
        while let Some(permanent) = s.next_permanent(&mut permanents) {
            s.record_last_known(t, permanent)?;
        }
        s.record_paid_group(chosen)?;
        return Ok(());
    }
    let Some(slot) = s.each_token(chosen).sole() else {
        if (super::top(s).ability_in(t)).is_some_and(|ability| {
            ability.reads_each_paid()
                && (!ability.cost().exiles_chosen() || action == CostAction::Exile)
        }) {
            s.record_paid_group(chosen)?;
        }
        return Ok(());
    };
    if action == CostAction::Exile
        && (super::top(s).ability_in(t)).is_some_and(vellum_card::Ability::reads_each_paid)
    {
        s.record_paid_group(chosen)?;
        return Ok(());
    }
    if matches!(
        action,
        CostAction::Sacrifice
            | CostAction::ReturnToHand
            | CostAction::BeamUp { .. }
            | CostAction::Exile
    ) && let Some(permanent) = s.permanent_at(slot)
    {
        crate::continuous::layers::refresh(s, t, sink)?;
        s.record_last_known(t, permanent)?;
        // Asked while its Auras and Equipment are still attached to it, of the row just
        // made or of one made earlier in this casting.
        if t.can(Capability::ReadsModified) {
            let you = s.controller(slot);
            let modified = Filter::Modified.matches(s, t, slot, you, &Words::NONE);
            s.note_modified(permanent.into(), modified);
        }
    }
    let object = s.object_ref(slot);
    s.record_paid_object(object);
    Ok(())
}
