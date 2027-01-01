//! The static abilities of permanents that change where an object goes.
//!
//! Implements: none. Finds the replacements that its parent module applies to a move.

use super::{
    Destination, Destinations, MOST, Move, Source, Then, effect_destination, lasting, may_replace,
    own_move, replacements,
};
use crate::bitboard::Bitboard;
use crate::card::{
    Ability, AbilityKind, ObjectAbility, Prompt, Purpose, Replaced, Replacement, Rewrite,
};
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::filter::{Evaluate, enchanted_as_x, source_as_x};
use crate::fixed::{Fixed, Full};
use crate::layout::{Layout, Queue};
use crate::replacement::event::{Entry, ReplacementKind, Sink};
use crate::state::{State, Zone};
use crate::table::{Capability, GameTable};
use vellum_card::{Filter, Place};
use vellum_kernel::reference::Spell;
use vellum_kernel::stacks::TokenMultiplicity as _;
use vellum_kernel::{Number as _, UnsignedNumber as _};

/// The static abilities of permanents that replace the object in `slot` being put into `to`,
/// each with the zone it goes to instead, in the order of the battlefield: "If a card or token
/// would be put into a graveyard from anywhere, exile it instead." The filter is read for the
/// permanent's controller. A permanent's replacement of its own move ("If this would be put
/// into a graveyard from anywhere, exile it instead", [`Replaced::ThisPutInto`]) applies to
/// that permanent alone.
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
        // See CR 614.1a. With "another", the permanent with the ability dies while the others are
        // exiled.
        (
            Replaced::Dies(objects) | Replaced::OtherDies(objects),
            rewrite @ (Rewrite::ExileLinked | Rewrite::ExileThenTrigger(_) | Rewrite::ToZone(_)),
        ) if from == Zone::Battlefield
            && to == Zone::Graveyard
            && (p != slot || matches!(r.replaces, Replaced::Dies(_))) =>
        {
            let instead = if let Rewrite::ToZone(instead) = rewrite {
                instead
            } else {
                Zone::Exile
            };
            Some((objects, instead.into()))
        }
        // CR 614.6: "If an event is replaced, it never happens." The creature does not die.
        (Replaced::ThisDies, rewrite)
            if p == slot
                && a.kind() == AbilityKind::Replacement
                && from == Zone::Battlefield
                && to == Zone::Graveyard =>
        {
            Some((&Filter::Any, of_own_death(rewrite)?))
        }
        // See CR 614.1a. One already going to exile goes there.
        (Replaced::ThisLeaves, Rewrite::ToZone(instead))
            if p == slot
                && a.kind() == AbilityKind::Replacement
                && from == Zone::Battlefield
                && !matches!(to, Zone::Battlefield | Zone::Exile) =>
        {
            Some((&Filter::Any, instead.into()))
        }
        (Replaced::ThisPutInto(zone), Rewrite::ToZone(instead))
            if p == slot && a.kind() == AbilityKind::Replacement && zone == to =>
        {
            Some((&Filter::Any, instead.into()))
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
                Some(
                    Rewrite::ExileLinked | Rewrite::ExileThenTrigger(_) | Rewrite::ExileAndTakeTurn
                )
            ) || rewrite == Some(Rewrite::ToZone(Zone::Exile))
                && may_replace(s, t, p, ReplacementKind::ExileLink);
            let then = (linked.then_some(Then::Ability(p, ability))).or(instead.then);
            Some((p, ability, Destination { then, ..instead }))
        },
    )
}

/// Where a permanent whose own death `rewrite` replaces goes instead, if it does replace it.
#[inline]
fn of_own_death<S>(rewrite: Rewrite) -> Option<Destination<S>> {
    if let Rewrite::ToZone(instead) = rewrite {
        Some(instead.into())
    } else if rewrite == Rewrite::ToLibraryBottom {
        Some(Destination::BOTTOM_OF_LIBRARY)
    } else if rewrite == Rewrite::MayToLibraryTop {
        Some(Destination::TOP_OF_LIBRARY)
    } else if rewrite == Rewrite::ToHandRevealedUnplayable {
        Some(Destination {
            then: Some(Then::BarFromPlay),
            ..Zone::Hand.into()
        })
    } else {
        (rewrite == Rewrite::ExileAndTakeTurn).then_some(Zone::Exile.into())
    }
}

/// The value of X with which the permanent in `p` reads `objects`: itself, for "dealt damage by
/// this creature this turn", or the player it enchants, for "enchanted player's graveyard".
#[inline]
fn subject_as_x<L: Layout>(s: &State<L>, t: &GameTable, p: L::Slot, objects: &Filter) -> u32 {
    if t.can(Capability::ReadsDamagedBy) && objects.reads_damaged_by() {
        source_as_x(p)
    } else if t.can(Capability::ReadsDamagedBy) && objects.reads_damaged_by_host() {
        // "Dealt damage by enchanted creature": the host is the source that dealt it.
        s.object(p).attached_to().map_or(0, source_as_x)
    } else if t.can(Capability::PlayerAttachments) {
        enchanted_as_x(s, p)
    } else {
        0
    }
}

/// Offer one representative effect for each distinct result of the move.
pub(super) fn choose_destination<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    found: &Destinations<L::Slot>,
) -> Result<Destination<L::Slot>, Full> {
    let mut destinations = Fixed::<Option<Destination<L::Slot>>, MOST>::new();
    let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
    for &(source, destination) in found.iter().flatten() {
        if destinations.as_slice().contains(&Some(destination)) {
            continue;
        }
        destinations.push(Some(destination))?;
        let shown = match source {
            Source::Effect(_)
            | Source::Own(_)
            | Source::Commander
            | Source::Astrotorium
            | Source::Finality => slot,
            Source::Ability(permanent, _) => permanent,
            Source::Lasting(since) => lasting::shown(s, t, since)?.unwrap_or(slot),
        };
        options.push(Opt::Object(shown))?;
    }
    let first = destinations.as_slice()[0].expect("a competing replacement");
    let Some(player) = s.controller_or_owner(slot) else {
        return Ok(first);
    };
    let decision = Decision::options(
        player,
        DecisionKind::ChooseObject,
        options,
        Prompt::new(Purpose::Replace),
    );
    let chosen = super::answer(s, sink, &decision)?
        .as_index()
        .and_then(|i| destinations.as_slice().get(i).copied().flatten());
    Ok(chosen.unwrap_or(first))
}

/// Whether the controller of the permanent in `slot`, which would be put into a graveyard, puts it on
/// top of its owner's library instead, as an ability of the permanent offers
/// ([`Rewrite::MayToLibraryTop`]). Several such abilities ask once, since a yes to any of them does
/// the same.
#[cold]
#[inline(never)]
pub(super) fn whether_on_top<L: Layout>(
    s: &State<L>,
    sink: &mut Sink<L>,
    slot: L::Slot,
) -> Result<bool, Full> {
    if let Some(&(_, yes)) = sink.on_top.iter().find(|&&(asked, _)| asked == slot) {
        return Ok(yes);
    }
    let Some(player) = s.controller_or_owner(slot) else {
        return Ok(false);
    };
    let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
    options.push(Opt::Yes)?;
    options.push(Opt::No)?;
    let prompt = Prompt::new(Purpose::Move).places(Place::Top, Place::Graveyard);
    let question = Decision::options(player, DecisionKind::YesNo, options, prompt)
        .about(Bitboard::single(slot));
    let answer = super::answer(s, sink, &question)?;
    Ok(question.candidates.option(answer) == Some(Opt::Yes))
}

/// The first destination in `found`, once only what agrees with the number of tokens of a stack
/// that its controller chose to put on top of their library ([`part_for_top`]) is left in it: for
/// one of those, that replacement, and for one of the rest, any other, if there is one. With no
/// other it stays, and is declined.
pub(super) fn first_as_told<L: Layout>(
    sink: &Sink<L>,
    slot: L::Slot,
    found: &mut Destinations<L::Slot>,
) -> Result<Option<Destination<L::Slot>>, Full> {
    if L::Multiplicity::SUPPORTED
        && let Some(&(_, top)) = sink.on_top.iter().find(|&&(asked, _)| asked == slot)
    {
        let agrees =
            |instead: Destination<L::Slot>| (instead == Destination::TOP_OF_LIBRARY) == top;
        if found.iter().flatten().any(|&(_, instead)| agrees(instead)) {
            let mut kept = Destinations::<L::Slot>::new();
            for &(source, instead) in found.iter().flatten() {
                if agrees(instead) {
                    kept.push(Some((source, instead)))?;
                }
            }
            *found = kept;
        }
    }
    Ok((found.as_slice().first().copied().flatten()).map(|(_, instead)| instead))
}

/// The most tokens of a stack that may be chosen one number at a time.
const MOST_NUMBERS: u64 = 1000;

/// Each token of a stack has the replacement of [`whether_on_top`] for itself (see CR 614.1a), so
/// before `objects` are put into a graveyard the controller of each stack among them that has it is
/// asked how many of its tokens go on top instead, and that many are split from the rest. Returns
/// `objects` with the tokens split off.
#[cold]
#[inline(never)]
pub(super) fn part_for_top<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    objects: Bitboard<L::Slot>,
) -> Result<Bitboard<L::Slot>, Full> {
    let mut chosen = Vec::new();
    for &slot in s.battlefield() {
        if !objects.contains(slot) {
            continue;
        }
        let tokens = s.multiplicity(slot);
        let offers = tokens > 1
            && s.object(slot).on_battlefield()
            && static_destinations(s, t, slot, Zone::Battlefield, Zone::Graveyard)
                .any(|(.., instead)| instead == Destination::TOP_OF_LIBRARY);
        let Some(player) = s.controller_or_owner(slot).filter(|_| offers) else {
            continue;
        };
        let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
        for n in (0..=tokens.min(MOST_NUMBERS)).chain((tokens > MOST_NUMBERS).then_some(tokens)) {
            options.push(Opt::Number(
                L::Count::try_from_u64(n).ok_or_else(Full::here)?,
            ))?;
        }
        let prompt = Prompt::new(Purpose::ChooseNumber);
        let question = Decision::options(player, DecisionKind::Mode, options, prompt)
            .about(Bitboard::single(slot));
        let answer = super::answer(s, sink, &question)?;
        let Some(Opt::Number(n)) = question.candidates.option(answer) else {
            unreachable!("a number among the numbers offered");
        };
        chosen.push((slot, n.to_u64()));
    }
    let mut moving = objects;
    for (slot, top) in chosen {
        let tokens = s.multiplicity(slot);
        if top > 0 && top < tokens {
            let apart = s.split_token_stack(sink, slot, top)?;
            moving.insert(apart);
            sink.on_top.push((apart, true));
        }
        sink.on_top.push((slot, top == tokens));
    }
    Ok(moving)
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

/// The card of the first permanent that would replace a resolving spell's move to the graveyard.
#[cold]
#[inline(never)]
pub(crate) fn graveyard_replacer<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> Option<L::Card> {
    static_destinations(s, t, slot, Zone::Stack, Zone::Graveyard)
        .next()
        .map(|(permanent, ..)| s.definition(permanent).record(t).0)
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
        end: None,
    };
    let mut lasting = false;
    lasting::destinations(s, t, sink, &proposal, None, &mut |_, _| {
        lasting = true;
        Ok(())
    })?;
    Ok(lasting
        || replaces_graveyard_from_stack(s, t, spell.slot())
        || own_move::may_replace(s, t, &proposal)
        || (s.move_replacements(spell.into()))
            .any(|r| effect_destination::<L::Slot>(r, to).is_some()))
}
