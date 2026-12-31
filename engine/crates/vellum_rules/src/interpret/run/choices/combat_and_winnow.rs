//! Combat-group sacrifice-and-reveal ([`vellum_card::ChoiceEffect::SacrificeFromHitThenReveal`])
//! and per-player keep-sharing-a-type ([`vellum_card::ChoiceEffect::KeepSharingWithChosen`]).
//!
//! Implements: none. Dispatches combat-group sacrifice-and-reveal and shared-type keep under the parent module's choice rules.

use vellum_card::{
    Filter, LibraryOrder, LibraryRest, Objects, Players, Prompt, Purpose, PutTo, Types, prompt,
};
use vellum_kernel::filter::{creature_types, subtypes_share_creature_type};

use crate::actions::reveal::reveal;
use crate::actions::sacrifice;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::continuous::rule_change;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::state::Zone;
use crate::zones::library;

/// "You may sacrifice one of them. If you do, reveal cards from the top of your library until you
/// reveal a creature card that shares a creature type with the sacrificed creature. Put that card
/// onto the battlefield and the rest on the bottom of your library in a random order."
///
/// The candidate group is the creatures carried by the resolving combat damage batch trigger
/// ([`crate::stack::trigger::attack::carry_dealers`]), restricted to those the controller still
/// controls on the battlefield and can legally sacrifice. The sacrificed creature's creature types
/// are captured before it leaves the battlefield (last-known information; see [CR 608.2h]).
/// A creature with no creature types shares a creature type with no card.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
#[cold]
#[inline(never)]
pub(super) fn sacrifice_from_hit_then_reveal<L: Layout>(
    run: &mut Run<'_, '_, L>,
) -> Result<Outcome<L>, Stop> {
    let you = run.you();
    let carried = run.scene().objects(Objects::CarriedYouControl);
    let candidates = {
        let table = run.scene().t;
        let state = run.state();
        let on_bf = carried.filter(|slot| {
            state.object(slot).zone() == Zone::Battlefield && state.controller(slot) == you
        });
        run.sacrificable(on_bf)
            .filter(|_slot| !rule_change::cant_cause_sacrifice(state, table, you, you))
    };
    if candidates.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let (game, resolution) = run.resolving();
    let prompt = Prompt::new(Purpose::Sacrifice).most(1);
    let Some(chosen) = choices::may_pick(game, resolution, you, candidates, prompt)? else {
        return Ok(Outcome::NOTHING);
    };
    // Retain the sacrificed creature's creature types as it last existed on the battlefield
    // before sacrificing it (see CR 608.2h).
    let table = run.scene().t;
    let retained_types = creature_types(run.state(), table, chosen);
    let permanent = run.state().permanents_in(Bitboard::single(chosen));
    let sacrificed = sacrifice::carry_out(run, permanent)?;
    if sacrificed.objects.is_empty() {
        return Ok(Outcome::NOTHING);
    }

    let (game, resolving) = run.resolving();
    let mut shown = Bitboard::EMPTY;
    let mut matched = Bitboard::EMPTY;
    let mut last = None;
    loop {
        let next = game
            .state
            .library_cards_from_top(you)
            .find(|&slot| !shown.contains(slot));
        let Some(slot) = next else { break };
        reveal(game, you, slot);
        shown.insert(slot);
        let is_creature = game.state.types(game.table, slot).contains(Types::CREATURE);
        let shares = is_creature
            && subtypes_share_creature_type(
                game.table,
                retained_types,
                creature_types(game.state, game.table, slot),
            );
        if shares {
            last = Some(slot);
            matched.insert(slot);
            break;
        }
    }
    let others = shown & !matched;
    if !matched.is_empty() {
        library::put_to(game, you, matched, PutTo::Battlefield { tapped: false })?;
    }
    let bottom = Prompt::new(Purpose::Arrange).places(prompt::Place::Bottom, prompt::Place::Bottom);
    let top = Prompt::new(Purpose::Arrange).places(prompt::Place::Top, prompt::Place::Top);
    library::put_rest(
        game,
        resolving,
        you,
        others,
        LibraryRest::Bottom(LibraryOrder::Random),
        (bottom, top),
    )?;
    Ok(Outcome {
        last,
        ..Outcome::acted_on(game.state, shown)
    })
}

/// "For each player, you choose a creature that player controls. Then each player sacrifices all
/// other creatures they control that don't share a creature type with the chosen creature they
/// control."
///
/// Reuses [`super::for_each_player`] in turn order (see CR 101.4, see CR 608.2d). Each chosen
/// creature is kept even if it has no creature types; every other creature that player controls
/// that shares no creature type with it is sacrificed simultaneously by its controller (see
/// [CR 701.21a]).
///
/// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
/// [CR 701.21a]: https://yawgatog.com/resources/magic-rules/#R70121a
#[cold]
#[inline(never)]
pub(super) fn keep_sharing_with_chosen<L: Layout>(
    run: &mut Run<'_, '_, L>,
) -> Result<Outcome<L>, Stop> {
    let prompt = Prompt::new(Purpose::Choose).most(1);
    let picked = super::for_each_player(
        run,
        Players::EachPlayer,
        Filter::Types(Types::CREATURE),
        prompt,
        true,
    )?;
    let chosen = picked.objects;
    let table = run.scene().t;
    let state = run.state();
    let creatures = state
        .permanents()
        .slots()
        .filter(|slot| state.derived(slot).types.contains(Types::CREATURE));
    let to_sacrifice = chosen
        .one_per_stack()
        .fold(Bitboard::EMPTY, |mut acc, anchor| {
            let controller = state.controller(anchor);
            let anchor_types = creature_types(state, table, anchor);
            acc |= creatures.filter(|other| {
                other != anchor
                    && state.controller(other) == controller
                    && !subtypes_share_creature_type(
                        table,
                        anchor_types,
                        creature_types(state, table, other),
                    )
            });
            acc
        });
    if to_sacrifice.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let permanents = run.state().permanents_in(to_sacrifice);
    Ok(sacrifice::carry_out(run, permanents)?)
}
