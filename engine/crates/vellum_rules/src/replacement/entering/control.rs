//! The player an entering permanent's own ability has it enter under
//! ([`Rewrite::EntersUnderChosenOpponent`]), or an effect of a resolved spell or ability
//! ([`Rewrite::EntersUnder`]).
//!
//! Implements: none. Asks the choice of a replacement whose rules the parent module applies.

use vellum_card::prompt::Purpose;
use vellum_card::{ChosenKind, Filter, Players, Prompt, Replacement};
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::query::Copiable;

use super::super::{Move, answer, damage, lasting};
use super::copying::entering_copy;
use super::modified::modify;
use super::taken::Taken;
use super::{choose, entering_player, kept_entering};
use crate::card::{Ability, AbilityIx, Replaced, Rewrite};
use crate::continuous::layers;
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::replacement::event::{Entry, Sink};
use crate::state::State;
use crate::table::GameTable;

/// What the object of `proposal` enters as a copy of ([`entering_copy`]), once the effects of
/// resolved spells and abilities have said under whose control it enters. They come first (see
/// [CR 616.1b]), so the player it then enters under makes the choices it asks. One that applies
/// only to what the object enters as a copy of is applied after that is chosen (see CR 616.1f). One
/// AND while no such effect replaces anything. What other permanents make of it as it enters comes
/// last ([`modify`]).
///
/// [CR 616.1b]: https://yawgatog.com/resources/magic-rules/#R6161b
#[inline]
pub(in crate::replacement) fn entering_as<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    proposal: &mut Move<L>,
    batch: &[L::Slot],
) -> Result<Option<Taken<L>>, Full> {
    if !s.has_lasting_replacements() {
        let taken = entering_copy(s, t, sink, proposal, batch)?;
        modify(s, t, sink, proposal, taken.as_ref().map(Taken::values))?;
        return Ok(taken);
    }
    let mut applied = Applied::<L>::new();
    under_another(s, t, sink, proposal, None, true, &mut applied)?;
    let taken = entering_copy(s, t, sink, proposal, batch)?;
    let copied = taken.as_ref().map(Taken::values);
    under_another(s, t, sink, proposal, copied, false, &mut applied)?;
    modify(s, t, sink, proposal, copied)?;
    Ok(taken)
}

/// Whether effects of several players may each have an object enter under that player's control, so
/// that a creature that returns from exile may ask which applies first. Only a game with such an
/// effect asks.
pub(crate) fn takers_may_ask<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    let mut takers = (s.lasting_replacements()).filter(|at| {
        lasting::replacement_of(t, at).is_some_and(|r| matches!(r.rewrite, Rewrite::EntersUnder(_)))
    });
    let first = takers.next().map(|at| at.player);
    takers.any(|at| Some(at.player) != first)
}

/// The effects that have applied to one entering object, by the card that started each and its
/// timestamp. A list that seldom holds one, so it does not allocate.
type Applied<L> = Vec<(<L as Layout>::Card, u16)>;

/// An effect that would have an object enter under the control of `taker`.
struct Found<L: Layout> {
    taker: Seat,
    source: L::Card,
    timestamp: u16,
}

/// "If a creature would enter the battlefield under an opponent's control this turn, it enters under
/// your control instead" ([`Replacement::enter_under`]): applies each such effect that has not yet
/// `applied` to the object of `proposal`, read as it would exist on the battlefield as a copy of
/// `copied` ([CR 614.12]). Where effects of several players apply, the player it would enter under
/// now chooses the next, and the player it then would enter under chooses among the rest, each
/// effect applying once ([CR 614.5]): "A replacement effect doesn't invoke itself repeatedly; it
/// gets only one opportunity to affect an event or any modified events that may replace that event."
/// So with one effect of each of two opponents, the creature of one goes to the other and back.
///
/// An object whose own ability has it enter under an opponent chosen for it
/// ([`Rewrite::EntersUnderChosenOpponent`]) has a second effect of this kind, and its controller
/// chooses which applies first. Its own is applied by [`entering_copy`]: `before_own` says that this call
/// comes before that, so choosing its own leaves the others for the call after it.
///
/// A permanent that would enter attacking under a player who is not the active player never attacks
/// (see [CR 506.3b]). A player who has left the game takes nothing (see CR 800.4b).
///
/// [CR 614.12]: https://yawgatog.com/resources/magic-rules/#R61412
/// [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
/// [CR 506.3b]: https://yawgatog.com/resources/magic-rules/#R5063b
#[cold]
#[inline(never)]
fn under_another<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    proposal: &mut Move<L>,
    copied: Option<Copiable<L>>,
    before_own: bool,
    applied: &mut Applied<L>,
) -> Result<(), Full> {
    let slot = proposal.slot;
    loop {
        let controller = entering_player(s, slot, proposal.entry.controller);
        let found = takers(s, t, proposal, controller, copied, applied)?;
        let Some(first) = found.first() else {
            return Ok(());
        };
        let own = before_own
            && s.opponents_of(controller).count() > 0
            && kept_entering(s, t, slot, proposal.entry, None, gives_control)?.is_some();
        let next = if found.len() == 1 && !own {
            first
        } else {
            let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
            // Each effect is shown by its card, or by its player where no card shows it.
            if own {
                options.push(Opt::Object(slot))?;
            }
            let mut shown = Vec::new();
            for each in &found {
                let card = damage::shown(s, t, each.source)?.map(Opt::Object);
                let option = card
                    .filter(|card| !options.as_slice().contains(card))
                    .unwrap_or(Opt::Player(each.taker));
                options.push(option)?;
                shown.push(option);
            }
            let d = Decision::options(
                controller,
                DecisionKind::ChooseObject,
                options,
                Prompt::new(Purpose::Replace),
            );
            let chosen = d.candidates.option(answer(s, sink, &d)?);
            let Some(place) = shown.iter().position(|&option| chosen == Some(option)) else {
                return Ok(());
            };
            &found[place]
        };
        applied.push((next.source, next.timestamp));
        proposal.entry.controller = Some(next.taker);
        if next.taker != s.turn().active() {
            proposal.entry.attacking = None;
        }
    }
}

/// The first effect of each player that would have the object of `proposal` enter under their
/// control rather than that of `controller`, and that has not `applied`. Two effects of one player
/// do the same, so nothing is asked between them.
fn takers<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    proposal: &Move<L>,
    controller: Seat,
    copied: Option<Copiable<L>>,
    applied: &Applied<L>,
) -> Result<Vec<Found<L>>, Full> {
    let as_it_enters = Entry {
        controller: Some(controller),
        ..proposal.entry
    };
    let mut found: Vec<Found<L>> = Vec::new();
    for at in s.lasting_replacements() {
        let Some(&Replacement {
            replaces: Replaced::Enters { objects, .. },
            rewrite: Rewrite::EntersUnder(Players::You),
        }) = lasting::replacement_of(t, &at)
        else {
            continue;
        };
        if applied.contains(&(at.source, at.timestamp))
            || found.iter().any(|each| each.taker == at.player)
            || !s.players().contains(at.player)
        {
            continue;
        }
        let words = s.words_by(None, at.effect.words);
        let objects: &Filter = objects;
        if layers::entered(
            s,
            t,
            proposal.slot,
            as_it_enters,
            copied,
            |as_it_would_exist| {
                objects.matches(as_it_would_exist, t, proposal.slot, at.player, &words)
            },
        )? {
            found.push(Found {
                taker: at.player,
                source: at.source,
                timestamp: at.timestamp,
            });
        }
    }
    Ok(found)
}

/// "This enchantment enters under the control of an opponent of your choice": the player the
/// object of `proposal` would enter under chooses one of their opponents, and it enters under
/// that player's control instead. It is chosen before anything reads who will control the
/// permanent, such as "permanents your opponents control enter tapped" (see [CR 616.1b]): "If any
/// of the replacement and/or prevention effects would modify under whose control an object would
/// enter the battlefield, one of them must be chosen." A permanent that enters as a copy of
/// `copied` has the ability only if what it copies does. A player with one opponent is not asked,
/// and one with none keeps the permanent.
///
/// [CR 616.1b]: https://yawgatog.com/resources/magic-rules/#R6161b
pub(super) fn under_chosen_opponent<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    proposal: &mut Move<L>,
    copied: Option<Copiable<L>>,
) -> Result<(), Full> {
    let (slot, entry) = (proposal.slot, proposal.entry);
    let Some(ability) = kept_entering(s, t, slot, entry, copied, gives_control)? else {
        return Ok(());
    };
    crate::coverage::hit(ability);
    let chooser = entering_player(s, slot, entry.controller);
    let chosen = choose::player(s, sink, slot, chooser, ChosenKind::Opponent)?;
    if let Some(ChosenValue::Player(opponent)) = chosen {
        proposal.entry.controller = Some(opponent);
    }
    Ok(())
}

/// The ability of `face` that has its permanent enter under a chosen opponent, with its index.
fn gives_control(face: &crate::card::Face) -> Option<(AbilityIx, &'static Ability)> {
    (0u8..).zip(face.abilities).find_map(|(n, ability)| {
        let r = ability.replacement()?;
        (r.replaces == Replaced::ThisEnters && r.rewrite == Rewrite::EntersUnderChosenOpponent)
            .then_some((AbilityIx::new(n), ability))
    })
}
