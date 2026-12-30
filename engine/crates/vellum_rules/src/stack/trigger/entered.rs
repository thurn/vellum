//! The amount an enters ability carries from its creature's spell, and the amount an ability that
//! triggers on the casting of a spell carries from it.
//!
//! Implements: none. The trigger module declares the rules of trigger events (see CR 603.2).

use vellum_card::definition::Shape;
use vellum_card::{Amount, FaceIx, Node, Objects, PaidAmount, TriggerEvent};
use vellum_kernel::Number as _;
use vellum_kernel::mana_memory::marks::ManaMark;

use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{AbilityRef, ObjectRef, PendingTrigger, State, TriggeredAbility, Zone};
use crate::table::{Capability, GameTable};

/// The player whom an "enters" ability that watches every player's permanents carries: for one that
/// says "that player", the player under whose control the permanent `object` entered, and otherwise
/// the ability's own controller, whom no effect reads.
#[inline]
pub(super) fn recorded_player<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    of: &AbilityRef<L, TriggeredAbility>,
    object: ObjectRef<L>,
) -> Seat {
    let you = of.controller.seat();
    let controller = s.controller(object.slot);
    if controller != you
        && t.can(Capability::NamesEntrantsController)
        && super::ability(t, of).names_the_entrants_controller()
    {
        controller
    } else {
        you
    }
}

/// The player whom the ability `of`, triggered as `caster` cast `spell`, carries: for one that asks
/// whether another player spent mana to cast it ([`Ability::asks_who_assisted`]), the player who did.
/// The ability needs them once the spell has left the stack (see CR 608.2h). Otherwise the caster.
///
/// [`Ability::asks_who_assisted`]: vellum_card::Ability::asks_who_assisted
#[inline]
pub(super) fn cast_player<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    of: &AbilityRef<L, TriggeredAbility>,
    spell: ObjectRef<L>,
    caster: Seat,
) -> Seat {
    if t.can(Capability::Assist)
        && let Some((helper, _)) = s.assisted_by(spell.slot)
        && super::ability(t, of).asks_who_assisted()
    {
        helper
    } else {
        caster
    }
}

/// The amount an enters ability carries: the X of its creature's spell (see CR 107.3m), or, for an
/// ability that counts the times its creature was kicked or its squad cost was paid
/// ([`PaidAmount::TimesKicked`]), that count, which the ability needs once the creature has left
/// (see CR 608.2h). Galadhrim Brigade's ruling: "If the spell resolves but the creature with squad
/// leaves the battlefield before its squad ability resolves, you'll still create the token copies."
/// An ability that reads the toughness of the creature its creature's emerge cost sacrificed
/// ([`PaidAmount::EmergeToughness`]) keeps that number the same way.
#[inline]
pub(super) fn entered_amount<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    of: &AbilityRef<L, TriggeredAbility>,
    object: ObjectRef<L>,
) -> L::Count {
    if t.can(Capability::EntersReadingManaSpent) && targets_mana_spent(t, of) {
        // A copy and a permanent that was not cast have none (see CR 707.10).
        L::Count::try_from_u64(s.mana_spent(object.slot).into()).expect("kept as a count")
    } else if t.can(Capability::MarksMana)
        && let Some(mark) = mark_read(t, of)
    {
        s.mana_spent_from(object.slot, mark)
    } else if t.can(Capability::ManaSpent)
        && let Some(color) = color_read(t, of)
    {
        L::Count::try_from_u64(s.color_spent(object.slot, color).into()).expect("kept as a count")
    } else if t.can(Capability::EntersReadingManaSpent)
        && super::ability(t, of).counts_colors_as_it_enters()
    {
        L::Count::try_from_u64(s.colors_spent_on(object.slot).count_ones().into())
            .expect("at most five colors")
    } else if t.can(Capability::ReadsConvokers)
        && of.source == Some(object)
        && counts_convokers(t, of)
    {
        s.convoked_by(object.slot)
    } else if t.can(Capability::ReadsDevoured)
        && of.source == Some(object)
        && let Some(devoured) = devoured_read(s, t, of, object)
    {
        devoured
    } else if t.can(Capability::ReadsEmergeToughness)
        && of.source == Some(object)
        && super::ability(t, of).reads_emerge_toughness_as_it_enters()
    {
        s.emerge_toughness(object.slot)
    } else if t.can(Capability::EntersCountingKicks) && t.can(Capability::Replicate) {
        kicks_or_x(s, t, of, object)
    } else {
        s.x_of(object.slot)
    }
}

/// Has an ability that triggered as its permanent entered carry the counters that are on the
/// permanent now, as the ability is put on the stack
/// ([`TriggerEvent::EntersCounting`]): the effect that put the permanent onto the battlefield may
/// have changed them since the ability triggered. Its targets are chosen now, as a spell's are (see
/// CR 603.3d), so this is when their number is determined (see [CR 601.2c]): "Once the number of
/// targets the spell has is determined, that number doesn't change, even if the information used to
/// determine the number of targets does." A permanent that has left by now is counted as it last
/// was (see CR 608.2h).
///
/// [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
#[cold]
#[inline(never)]
pub(super) fn count_again<L: Layout>(s: &State<L>, t: &GameTable, tr: &mut PendingTrigger<L>) {
    let Some(TriggerEvent::EntersCounting(kind)) = super::ability(t, &tr.of)
        .trigger()
        .map(|trigger| trigger.event)
    else {
        return;
    };
    let Some(object) = tr.info.object else {
        return;
    };
    if s.is_current(object) {
        tr.info.amount = s.counters_of(object.slot, kind);
    } else if let Some(known) = s.last_known(object) {
        tr.info.amount = known.counters.get(kind);
    }
}

/// Whether the permanent in `slot`, which has just entered, entered transformed
/// (see [CR 712.11a]): "If a spell or ability puts a double-faced card onto the battlefield
/// “transformed” or “converted,” it enters the battlefield with its back face up." A modal
/// double-faced one with its back face up is not transformed, by Corruption of Towashi's ruling.
///
/// [CR 712.11a]: https://yawgatog.com/resources/magic-rules/#R71211a
#[cold]
#[inline(never)]
pub(super) fn transformed<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    s.object(slot).face() == FaceIx::BACK
        && t.def(s.card_really_is(slot)).shape == Shape::Transforming
}

/// Whether the ability's targets are bounded by the mana spent to cast its source, as
/// "return target ... card with mana value X or less, where X is the amount of mana spent to
/// cast this creature". The amount is fixed once the spell is cast, so the value read as the
/// permanent enters is its last known one should it leave before the ability resolves
/// (see CR 608.2h).
#[cold]
#[inline(never)]
fn targets_mana_spent<L: Layout>(t: &GameTable, of: &AbilityRef<L, TriggeredAbility>) -> bool {
    (super::ability(t, of).targets().iter()).any(|spec| spec.filter.reads_mana_spent())
}

/// The X of `spell`, for an ability of that spell which triggered on its casting and reads X, as
/// "when you cast this spell, draw X cards" does (see CR 107.3i). It is read as the ability
/// triggers, so it is kept should the spell leave the stack first. `None` for any other ability
/// and for an X of 0.
#[cold]
#[inline(never)]
pub(super) fn own_spell_x<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    of: &AbilityRef<L, TriggeredAbility>,
    spell: ObjectRef<L>,
) -> Option<L::Count> {
    let x = s.spell(spell).and_then(|spell| s.spell_entry(spell))?.x;
    let mut reads = false;
    if !x.is_zero() {
        super::ability(t, of).walk(&mut |node| {
            reads |= matches!(node, Node::Amount(Amount::X));
        });
    }
    reads.then_some(x)
}

/// [`entered_amount`] in a game with an enters ability that counts such payments of its
/// creature's spell, and with a cost paid any number of times.
#[cold]
#[inline(never)]
fn kicks_or_x<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    of: &AbilityRef<L, TriggeredAbility>,
    object: ObjectRef<L>,
) -> L::Count {
    if super::ability(t, of).counts_kicks_as_it_enters() {
        s.times_kicked(object.slot)
    } else {
        s.x_of(object.slot)
    }
}

/// Whether the permanent in `slot`, which entered the battlefield from `from`, "entered from" `zone`
/// "or was cast from" it. A spell enters from the stack (see CR 608.3), and the permanent it
/// becomes remembers where it was cast from; a token that a copy of a spell becomes was not cast.
#[cold]
#[inline(never)]
pub(super) fn came_from<L: Layout>(s: &State<L>, slot: L::Slot, from: Zone, zone: Zone) -> bool {
    from == zone || (from == Zone::Stack && s.cast_from(slot) == Some(zone))
}

/// How much of the mana spent to cast `spell` the ability `of`, which triggered on the casting of
/// it, counts by what made it ([`PaidAmount::ManaSpentFromType`]), and 0 where it counts none. The
/// number no longer changes, so it is the last known one of a spell that leaves the stack before
/// the ability resolves (see CR 608.2h). One AND in a game with no such ability.
///
/// [`PaidAmount::ManaSpentFromType`]: vellum_card::PaidAmount::ManaSpentFromType
#[inline]
pub(super) fn cast_amount<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    of: &AbilityRef<L, TriggeredAbility>,
    spell: ObjectRef<L>,
) -> Option<L::Count> {
    if t.can(Capability::MarksMana) && t.mana_marks_of_spells_cast() != 0 {
        mark_read(t, of).map(|mark| s.mana_spent_from(spell.slot, mark))
    } else {
        None
    }
}

/// The color the ability counts the mana spent of, as "for each {U}{U} spent to cast it" does
/// ([`PaidAmount::ColorSpent`]). What was spent never changes, so the number read as the permanent
/// enters is its last known one should it leave before the ability resolves (see CR 608.2h).
#[cold]
#[inline(never)]
fn color_read<L: Layout>(
    t: &GameTable,
    of: &AbilityRef<L, TriggeredAbility>,
) -> Option<vellum_card::ManaColor> {
    let mut read = None;
    super::ability(t, of).walk(&mut |node| {
        if let Node::Amount(Amount::Paid(PaidAmount::ColorSpent(_, color))) = node {
            read = Some(*color);
        }
    });
    read
}

/// The number of the mark that the ability counts mana by, as "for each mana from a Cave spent to
/// cast it" does ([`ManaMark`]). What was spent never changes, so the number read
/// as the permanent enters is its last known one (see CR 608.2h).
#[cold]
#[inline(never)]
fn mark_read<L: Layout>(t: &GameTable, of: &AbilityRef<L, TriggeredAbility>) -> Option<u8> {
    let mut read = None;
    super::ability(t, of).walk(&mut |node| {
        if let Some((_, mark)) = ManaMark::asked(node) {
            read = t.mana_mark(mark);
        }
    });
    read
}

/// Whether the ability counts the creatures that convoked its source, as "where X is the number of
/// creatures that convoked this creature" does ([`Objects::Convoked`]). How many did never
/// changes, so the number read as the permanent enters is its last known one (see CR 608.2h).
#[cold]
#[inline(never)]
fn counts_convokers<L: Layout>(t: &GameTable, of: &AbilityRef<L, TriggeredAbility>) -> bool {
    let mut counts = false;
    super::ability(t, of).walk(&mut |node| {
        counts |= matches!(node, Node::Amount(Amount::Count(Objects::Convoked)));
    });
    counts
}

/// What the ability counts of what its source devoured, as "it deals damage equal to twice the
/// number of Goblins it devoured" does ([`Amount::Devoured`], [`Amount::DevouredMatching`]). It
/// never changes, so the number read as the permanent enters is its last known one (see CR 608.2h).
#[cold]
#[inline(never)]
fn devoured_read<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    of: &AbilityRef<L, TriggeredAbility>,
    object: ObjectRef<L>,
) -> Option<L::Count> {
    let mut read = None;
    super::ability(t, of).walk(&mut |node| {
        if let Node::Amount(Amount::Devoured(_)) = node {
            read = Some(s.devoured_of(object.slot));
        } else if let Node::Amount(Amount::DevouredMatching(..)) = node {
            read = Some(s.devoured_matching_of(object.slot));
        }
    });
    read
}
