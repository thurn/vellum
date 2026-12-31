//! [`vellum_card::Effect::OneOf`]: "[do this] or [do that]", of which the controller, or the
//! player that [`vellum_card::ChoiceEffect::OneOfBy`] names, chooses one as the spell or ability
//! resolves.
//!
//! Implements: CR 701.55a, CR 701.55b, CR 701.55c

use vellum_card::{
    Ability, ChoiceEffect, Effect, Players, Prompt, Purpose, Replaced, Replacement, Rewrite,
};

use crate::bitboard::Bitboard;
use crate::card::{Flow, Stop};
use crate::continuous::layers;
use crate::decision::{DecisionKind, Opt};
use crate::filter::is_for;
use crate::ids::Seat;
use crate::interpret::{Run, choices};
use crate::layout::Layout;
use crate::replacement::event::ReplacementKind;
use crate::replacement::replacements;
use vellum_kernel::UnsignedNumber as _;

/// Which instructions a player is offered.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Offer {
    /// Those that can be done (see CR 608.2d).
    Possible,
    /// Those that can be done, and declining.
    OrNone,
    /// All of them, for a villainous choice ([CR 701.55b]): "While facing a villainous choice, a
    /// player may choose an option that is illegal or impossible. In that case, they perform as
    /// much of the action as is possible. This is an exception to rule 608.2d."
    ///
    /// [CR 701.55b]: https://yawgatog.com/resources/magic-rules/#R70155b
    Every,
}

/// Has the player `player` names choose one of `effects`, any of them if `villainous`. For a player
/// who has left the game another one chooses, an opponent of the controller if there is one (see
/// CR 800.4g).
pub(super) fn by<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Players,
    effects: &'static [Effect],
    villainous: bool,
) -> Flow {
    let Some(chooser) = run.chooser(player) else {
        return Ok(());
    };
    if !villainous {
        return instruction(run, chooser, effects, Offer::Possible);
    }
    // What the instructions before the choice did, which every time it is faced reads.
    let before = run.outcome();
    let more = additional_choices(run, chooser)?;
    instruction(run, chooser, effects, Offer::Every)?;
    for _ in 0..more {
        run.set_outcome(before);
        instruction(run, chooser, effects, Offer::Every)?;
    }
    Ok(())
}

/// How many more times than once `player` faces the villainous choice they are about to face
/// ([CR 701.55c]): "A replacement effect may replace an instruction to face a villainous choice with
/// an instruction to face that choice some number of additional times. In that case, the entire
/// process described in rule 701.55a is performed for that player the appropriate number of times
/// one at a time." Each such ability adds one (see CR 614.5), read once before the first choice, so
/// a source that the first choice removes still adds its own. One test in a game with no such card.
///
/// [CR 701.55c]: https://yawgatog.com/resources/magic-rules/#R70155c
fn additional_choices<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
) -> Result<u32, crate::fixed::Full> {
    let game = run.game();
    if !(game.table.replaces_any()).replaces(ReplacementKind::VillainousChoice) {
        return Ok(0);
    }
    layers::refresh(game.state, game.table, game.sink)?;
    let s = game.state();
    let pick = |slot, _: &Ability, r: &Replacement| match *r {
        Replacement {
            replaces: Replaced::VillainousChoice(players),
            rewrite: Rewrite::AdditionalVillainousChoice,
        } if is_for(&players, player, s.controller(slot)) => Some(()),
        _ => None,
    };
    let mut more = 0_u32;
    let kind = ReplacementKind::VillainousChoice;
    for (_, _, ability, ()) in replacements(s, game.table, kind, pick) {
        more = more.saturating_add(1);
        crate::coverage::hit(ability);
    }
    Ok(more)
}

/// Has `chooser` choose one of `effects` and carries it out (see [CR 608.2d]): "The player
/// can’t choose an option that’s illegal or impossible". Only the possible ones are offered, by
/// their places among those written, and nothing happens where none is. The outcome is that of the instruction carried out.
///
/// A villainous choice offers them all ([CR 701.55a]): "“[A player] faces a villainous choice —
/// [option A], or [option B]” means “[A player] chooses [option A] or [option B]. Then all actions
/// in the chosen option are performed.”"
///
/// Out of line: only a game with a card that says such an "or" comes here.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
/// [CR 701.55a]: https://yawgatog.com/resources/magic-rules/#R70155a
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    chooser: Seat,
    effects: &'static [Effect],
    offer: Offer,
) -> Flow {
    // With two players left, each direction names the same neighbor, so none is asked.
    if let [
        first @ Effect::Choice(ChoiceEffect::ClaimFromNext { .. }),
        _,
    ] = effects
        && run.state().players().count() <= 2
    {
        return run.carry_out(first);
    }
    match choose(run, chooser, effects, offer)? {
        Some(effect) => run.carry_out(effect),
        None => run.carry_out_or_nothing(None),
    }
}

/// Which of `effects` `chooser` chooses, as [`instruction`] offers them, or none where none can be
/// done or the player declines.
pub(super) fn choose<L: Layout>(
    run: &mut Run<'_, '_, L>,
    chooser: Seat,
    effects: &'static [Effect],
    offer: Offer,
) -> Result<Option<&'static Effect>, Stop> {
    let mut offered: Vec<u8> = Vec::with_capacity(effects.len());
    for (place, effect) in (0..).zip(effects) {
        if offer == Offer::Every || possible(run, effect)? {
            offered.push(place);
        }
    }
    if offered.is_empty() {
        return Ok(None);
    }
    let optional = offer == Offer::OrNone;
    // "For each of them, that creature's controller faces a villainous choice": about that creature.
    let about = (offer == Offer::Every)
        .then_some(run.registers.each)
        .flatten()
        .map_or(Bitboard::EMPTY, Bitboard::single);
    let (game, resolution) = run.resolving();
    let prompt = Prompt::new(Purpose::OneOf);
    let options = offered
        .into_iter()
        .map(|place| Opt::Number(L::Count::from(place)))
        .chain(optional.then_some(Opt::Done));
    let chosen = choices::option(
        game,
        resolution,
        chooser,
        DecisionKind::Mode,
        options,
        prompt,
        about,
    )?;
    let Opt::Number(place) = chosen else {
        return Ok(None);
    };
    if optional {
        // The player took the optional action (see CR 603.2h).
        run.took_optional_action()?;
    }
    Ok(Some(&effects[usize::from(place.to_u8_saturating())]))
}

/// Whether `effect` can be done at all: a choice of an object needs one to choose, and a door
/// to unlock or lock needs such a door. A sacrifice of some number needs that many. A sequence is
/// as possible as its first instruction. An instruction that only does nothing, as drawing no cards
/// does, is still possible.
fn possible<L: Layout>(
    run: &mut Run<'_, '_, L>,
    effect: &Effect,
) -> Result<bool, crate::fixed::Full> {
    if let Effect::Sequence([first, ..]) = effect {
        return possible(run, first);
    }
    if let Effect::Choose {
        among,
        optional: false,
        ..
    } = *effect
    {
        return Ok(!run.scene().objects(among).is_empty());
    }
    // "Sacrifice two lands" needs two to sacrifice (see CR 608.2d): "The player can't choose an option
    // that's illegal or impossible".
    if let Effect::SacrificeChosen {
        player: players,
        filter,
        count,
        other,
        ..
    } = *effect
    {
        for player in run.in_turn_order(players) {
            let count = run.count_for(player, count)?;
            let able = crate::actions::sacrifice::candidates(run, player, filter, other);
            if run.state().count_objects(able) < u64::from(count) {
                return Ok(false);
            }
        }
        return Ok(true);
    }
    if let Effect::Doors { rooms, how } = *effect {
        return Ok(!crate::objects::room::doors(run, rooms, how)?.is_empty());
    }
    if let Effect::TurnFaceUp(objects) = *effect {
        let named = run.scene().objects(objects);
        let perms = run.permanents(objects).slots();
        let game = run.game();
        let (s, t) = (&*game.state, game.table);
        let exiled = (named & s.in_zone(crate::state::Zone::Exile))
            .any(|slot| s.object(slot).face().is_face_down());
        let permanent = perms.any(|slot| {
            crate::objects::face_down::can_turn_up(s, t, slot)
                || (s.object(slot).face().is_face_down()
                    && !crate::continuous::rule_change::cant_turn_face_up(s, t, slot)
                    && crate::objects::face_down::hides_instant_or_sorcery(s, t, slot))
        });
        return Ok(exiled || permanent);
    }
    Ok(true)
}
