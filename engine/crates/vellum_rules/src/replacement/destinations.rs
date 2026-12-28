//! The static abilities of permanents that change where an object goes.
//!
//! Implements: none. Finds the replacements that its parent module applies to a move.

use super::{Destination, Move, effect_destination, lasting, may_replace, own_move, replacements};
use crate::card::{Ability, AbilityKind, ObjectAbility, Replaced, Replacement, Rewrite};
use crate::filter::{Evaluate, enchanted_as_x, source_as_x};
use crate::fixed::Full;
use crate::layout::Layout;
use crate::replacement::event::{Entry, ReplacementKind, Sink};
use crate::state::{State, Zone};
use crate::table::{Capability, GameTable};
use vellum_card::Filter;
use vellum_kernel::reference::Spell;

/// The static abilities of permanents that replace the object in `slot` being put into `to`,
/// each with the zone it goes to instead, in the order of the battlefield: "If a card or token
/// would be put into a graveyard from anywhere, exile it instead." The filter is read for the
/// permanent's controller. A permanent's replacement of its own move ("If this would be put
/// into a graveyard from anywhere, reveal it and shuffle it into its owner's library
/// instead", [`Replaced::ThisPutInto`]) applies to that permanent alone.
#[allow(
    clippy::too_many_lines,
    reason = "one arm per move that a replacement names"
)]
pub(super) fn static_destinations<'a, L: Layout>(
    s: &'a State<L>,
    t: &'a GameTable,
    slot: L::Slot,
    from: Zone,
    to: Zone,
) -> impl Iterator<Item = (L::Slot, ObjectAbility, Destination<L::Slot>)> + 'a {
    let put_into = move |p, a: &Ability, r: &Replacement| match (
        r.replaces,
        r.rewrite.explicit_counter_count(),
    ) {
        (Replaced::PutInto(objects, zone), Rewrite::ToZone(instead))
            if a.kind() == AbilityKind::Replacement && zone == to =>
        {
            Some((objects, instead.into()))
        }
        (Replaced::PutInto(objects, zone), Rewrite::RevealAndPutOnBottom)
            if a.kind() == AbilityKind::Replacement && zone == to =>
        {
            Some((objects, Destination::BOTTOM_OF_LIBRARY))
        }
        (Replaced::PutIntoNotCycled(objects, zone), Rewrite::ToZone(instead))
            if a.kind() == AbilityKind::Replacement
                && zone == to
                && !crate::casting::is_being_cycled(s, t, slot) =>
        {
            Some((objects, instead.into()))
        }
        // See CR 614.6: "A modified event occurs instead". The counters belong
        // to the new object in exile (see CR 400.7), not to the dying permanent.
        (replaces, Rewrite::ToZoneWithCounters(zone, kind, count))
            if a.kind() == AbilityKind::Replacement =>
        {
            let objects = if let Replaced::PutInto(objects, original) = replaces
                && original == to
            {
                objects
            } else if replaces == Replaced::ThisDies
                && p == slot
                && from == Zone::Battlefield
                && to == Zone::Graveyard
            {
                &Filter::Any
            } else {
                return None;
            };
            Some((
                objects,
                Destination {
                    counter: Some((kind, count)),
                    ..zone.into()
                },
            ))
        }
        (Replaced::Dies(objects), Rewrite::ExileLinked)
            if from == Zone::Battlefield && to == Zone::Graveyard =>
        {
            Some((objects, Zone::Exile.into()))
        }
        (Replaced::Dies(objects), Rewrite::ToZone(instead))
            if from == Zone::Battlefield && to == Zone::Graveyard =>
        {
            Some((objects, instead.into()))
        }
        // See CR 614.1a. The permanent with the ability dies while the others are exiled.
        (Replaced::OtherDies(objects), Rewrite::ToZone(instead))
            if p != slot && from == Zone::Battlefield && to == Zone::Graveyard =>
        {
            Some((objects, instead.into()))
        }
        (Replaced::ThisDies, Rewrite::ToZone(instead))
            if p == slot
                && a.kind() == AbilityKind::Replacement
                && from == Zone::Battlefield
                && to == Zone::Graveyard =>
        {
            Some((&Filter::Any, instead.into()))
        }
        // CR 614.6: "If an event is replaced, it never happens." The creature does not die.
        (Replaced::ThisDies, rewrite @ (Rewrite::ToLibraryBottom | Rewrite::ExileAndTakeTurn))
            if p == slot
                && a.kind() == AbilityKind::Replacement
                && from == Zone::Battlefield
                && to == Zone::Graveyard =>
        {
            let instead = if rewrite == Rewrite::ToLibraryBottom {
                Destination::BOTTOM_OF_LIBRARY
            } else {
                Zone::Exile.into()
            };
            Some((&Filter::Any, instead))
        }
        (Replaced::ThisPutInto(zone), Rewrite::RevealAndShuffleIntoLibrary)
            if p == slot && a.kind() == AbilityKind::Replacement && zone == to =>
        {
            Some((&Filter::Any, Destination::SHUFFLED_INTO_LIBRARY))
        }
        _ => None,
    };
    replacements(s, t, ReplacementKind::Move, put_into).filter_map(
        move |(p, ability, a, (objects, instead))| {
            let x = subject_as_x(s, t, p, objects);
            if !objects.matches_x(s, t, slot, s.controller(p), &s.words_of(p), x) {
                return None;
            }
            crate::coverage::hit(a);
            // Each such ability exiles it with its own permanent, so each is another result.
            // So does "exile it instead" of a permanent with an ability about "cards exiled
            // with" it (see CR 607.2b), and an exile that gives an extra turn.
            let rewrite = a.replacement().map(|r| r.rewrite);
            let linked = matches!(
                rewrite,
                Some(Rewrite::ExileLinked | Rewrite::ExileAndTakeTurn)
            ) || rewrite == Some(Rewrite::ToZone(Zone::Exile))
                && may_replace(s, t, p, ReplacementKind::ExileLink);
            let then = linked.then_some((p, ability));
            Some((p, ability, Destination { then, ..instead }))
        },
    )
}

/// The value of X with which the permanent in `p` reads `objects`: itself, for "dealt damage by
/// this creature this turn", or the player it enchants, for "enchanted player's graveyard".
#[inline]
fn subject_as_x<L: Layout>(s: &State<L>, t: &GameTable, p: L::Slot, objects: &Filter) -> u32 {
    if t.can(Capability::ReadsDamagedBy) && objects.reads_damaged_by() {
        source_as_x(p)
    } else if t.can(Capability::PlayerAttachments) {
        enchanted_as_x(s, p)
    } else {
        0
    }
}

/// Whether a permanent would replace a resolving spell's move to the graveyard.
/// Even two effects that exile it can differ when one returns it later (see CR 616.1e).
pub(crate) fn replaces_graveyard_from_stack<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> bool {
    static_destinations(s, t, slot, Zone::Stack, Zone::Graveyard)
        .next()
        .is_some()
}

/// Whether a replacement effect would put `spell` elsewhere than into its owner's graveyard as it
/// resolves: one of a permanent, of the card itself, of an effect on the spell or of a lasting
/// effect. Those that the rules read only as a spell resolves
/// ([`crate::state::MoveReplacement::Rebound`] and the like) are left out.
#[cold]
#[inline(never)]
pub(crate) fn redirects_resolved_spell<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &Sink<L>,
    spell: Spell<L>,
) -> Result<bool, Full> {
    let to = Zone::Graveyard;
    let proposal = Move {
        slot: spell.slot(),
        from: Zone::Stack,
        to,
        entry: Entry::default(),
        cast: true,
        shuffle: false,
        bottom: false,
    };
    Ok(replaces_graveyard_from_stack(s, t, spell.slot())
        || own_move::may_replace(s, t, &proposal)
        || (s.move_replacements(spell.into()))
            .any(|r| effect_destination::<L::Slot>(r, to).is_some())
        || lasting::destination(s, t, sink, &proposal, None)?.is_some())
}
