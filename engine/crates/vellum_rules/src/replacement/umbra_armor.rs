//! Umbra armor (see [CR 702.89a]): "“Umbra armor” means “If enchanted permanent would be
//! destroyed, instead remove all damage marked on it and destroy this Aura.”"
//!
//! A game with a card that has it comes here for every destruction, by an effect or for damage,
//! because the Auras compete with the permanent's shield counters and regeneration shields (see
//! [CR 616.1]): "the affected object's controller (or its owner if it has no controller) or the
//! affected player chooses one to apply". Umbra armor is no regeneration, so an effect that says
//! a permanent can't be regenerated does not stop it, and nothing is tapped or leaves combat.
//!
//! A permanent that replaces the destruction with another effect ([`super::destroyed`]), of its
//! host or of any permanent its ability names, is one more of those to choose from, so its games come here too, and so do those of a permanent whose own
//! ability regenerates it each time ([`vellum_card::Rewrite::Regenerate`]). That and a regeneration
//! shield do the same to the permanent, so they are one option, and no shield is used up. A shield
//! that does something more as it is used is an option of its own ([`super::regeneration_shields`]).
//!
//! Implements: CR 702.89
//!
//! [CR 702.89a]: https://yawgatog.com/resources/magic-rules/#R70289a
//! [CR 616.1]: https://yawgatog.com/resources/magic-rules/#R6161

use vellum_card::prompt::Purpose;
use vellum_card::{Keywords, Prompt, Regeneration};
use vellum_kernel::Number as _;
use vellum_kernel::reference::{Permanent, Permanents};

use super::destroyed::{self, Instead};
use super::destruction::{
    can_be_regenerated, regenerate, regenerate_unshielded, remove_shield_counter, removes_counter,
};
use super::regeneration_shields;
use crate::bitboard::Bitboard;
use crate::continuous::{layers, rule_change};
use crate::decision::{Candidates, Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::game::Game;
use crate::layout::{Layout, Queue};
use crate::replacement::event::{self, Sink};
use crate::state::{CounterKind, SavedBy, State};
use crate::table::{Capability, GameTable};

/// A destruction: whether its permanents can be regenerated, and whether it is the result of an
/// effect rather than a state-based action, which a shield counter replaces (see CR 122.1c).
#[derive(Clone, Copy)]
pub(super) struct Cause {
    pub(super) regeneration: Regeneration,
    pub(super) by_effect: bool,
}

impl Cause {
    /// Umbra armor's own destruction of its Aura.
    const UMBRA_ARMOR: Cause = Cause {
        regeneration: Regeneration::Allowed,
        by_effect: true,
    };
    /// The state-based destruction of a creature for its damage (see CR 704.5g).
    const DAMAGE: Cause = Cause {
        regeneration: Regeneration::Allowed,
        by_effect: false,
    };
}

/// Of `permanents`, which `cause` would destroy together, those still destroyed after the
/// effects that replace their destruction, with the Auras whose umbra armor is one of those
/// ([CR 702.89a]): "instead remove all damage marked on it and destroy this Aura."
/// An Aura already among `permanents` is destroyed once with the rest, and an indestructible
/// one saves its permanent and stays. The destruction of the other Auras may be replaced in
/// turn. `chosen` holds what the controllers chose already for a state-based action
/// ([`Pending::ReplaceDestruction`](crate::state::Pending::ReplaceDestruction)); any other
/// choice is asked here.
///
/// [CR 702.89a]: https://yawgatog.com/resources/magic-rules/#R70289a
#[cold]
#[inline(never)]
pub(super) fn destroyed<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanents: Permanents<L>,
    cause: Cause,
    chosen: &[(L::Slot, SavedBy<L>)],
) -> Result<Bitboard<L::Slot>, Full> {
    let proposed = permanents.slots();
    let (mut saved, mut auras) = (Bitboard::EMPTY, Bitboard::EMPTY);
    let mut instead: Vec<Instead<L>> = Vec::new();
    let mut follows = Vec::new();
    // In battlefield order, never slot order: the events are seen in this order.
    let mut left = permanents;
    // The permanents regenerated become tapped together.
    event::as_one_event(s, t, sink, |s, sink| {
        while let Some(permanent) = s.next_permanent(&mut left) {
            let slot = permanent.slot();
            // Saving or destroying an Aura for an earlier permanent may have changed what
            // applies to this one.
            layers::refresh(s, t, sink)?;
            let options = replacements(s, t, permanent, cause)?;
            let applied = match *options.as_slice() {
                [] => continue,
                [only] => only,
                [first, ..] => {
                    let chosen = (options.iter().copied())
                        .find(|&option| chosen.contains(&(slot, named(option))));
                    if let Some(option) = chosen {
                        option
                    } else {
                        let d = question(s, slot, options);
                        let c = super::answer(s, sink, &d)?;
                        d.candidates.option(c).unwrap_or(first)
                    }
                }
            };
            saved.insert(slot);
            if applied == Opt::Done && destroyed::regenerates_itself(s, t, slot) {
                regenerate_unshielded(s, t, sink, permanent)?;
            } else if applied == Opt::Done {
                regenerate(s, t, sink, permanent, None)?;
            } else if let Some(then) = regeneration_shields::named(s, t, permanent, cause, applied)
                // One option stands for its shield counters and for a shield of its own ability.
                && !(applied == Opt::Object(slot)
                    && has_shield_counter(s, t, slot, cause)
                    && removes_counter(s, sink, slot)?)
            {
                regenerate(s, t, sink, permanent, Some(then))?;
                follows.push((s.object_ref(slot), then));
            } else if survival(s, t, permanent)?.is_some_and(|by| applied == Opt::Object(by))
                // One option stands for its shield counters and for an effect that no object shows.
                && !(applied == Opt::Object(slot)
                    && has_shield_counter(s, t, slot, cause)
                    && removes_counter(s, sink, slot)?)
            {
                s.use_survival(permanent);
                s.remove_damage(permanent);
            } else if applied == Opt::Object(slot) {
                remove_shield_counter(s, t, sink, permanent)?;
            } else if let Opt::Object(by) = applied {
                if let Some(effect) = destroyed::of_replacer(s, t, slot, by) {
                    instead.push(effect);
                } else {
                    s.remove_damage(permanent);
                    auras.insert(by);
                }
            }
        }
        Ok(())
    })?;
    for (regenerated, then) in follows {
        regeneration_shields::follow(&mut Game::new(&mut *s, t, &mut *sink), regenerated, then)?;
    }
    layers::refresh(s, t, sink)?;
    let auras = (auras & !proposed)
        .filter(|aura| !(s.derived(aura).keywords).contains(Keywords::INDESTRUCTIBLE));
    let mut destroyed_now = proposed & !saved;
    if !auras.is_empty() {
        let auras = s.permanents_in(auras);
        destroyed_now |= destroyed(s, t, sink, auras, Cause::UMBRA_ARMOR, &[])?;
    }
    if !instead.is_empty() {
        for effect in instead {
            destroyed::carry_out(&mut Game::new(&mut *s, t, &mut *sink), effect)?;
        }
        // An Aura that sacrificed itself is no longer there to be destroyed with the rest.
        destroyed_now = destroyed_now.filter(|slot| s.permanent_at(slot).is_some());
    }
    Ok(destroyed_now)
}

/// Of `lethal`, which a state-based action would destroy for their damage, those still destroyed
/// once the effects `chosen` ([`unresolved_destruction`]) have replaced the others'
/// destruction, with the Auras destroyed instead ([`destroyed`]).
pub(crate) fn destroyed_for_damage<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    lethal: Bitboard<L::Slot>,
    chosen: &[(L::Slot, SavedBy<L>)],
) -> Result<Bitboard<L::Slot>, Full> {
    let lethal = s.permanents_in(lethal);
    destroyed(s, t, sink, lethal, Cause::DAMAGE, chosen)
}

/// The effects that would replace the destruction of `permanent` by `cause`: each Aura with
/// umbra armor on it and each permanent with another such effect about it, one of each group of
/// interchangeable ones, as that Aura or permanent; its shield
/// counters, as the permanent itself; each shield that does something more as it is used, as the
/// object whose spell or ability made it or the player it keeps
/// ([`regeneration_shields::option`]); and any other regeneration, by a shield or by the
/// permanent's own ability, as [`Opt::Done`].
fn replacements<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    permanent: Permanent<L>,
    cause: Cause,
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    let slot = permanent.slot();
    let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
    let replacing = rule_change::umbra_armors(s, t, slot) | destroyed::replacers(s, t, slot);
    let auras = crate::engine::collapse(s, replacing);
    Candidates::<L>::extend_options(&mut options, auras, |out, aura| out.push(Opt::Object(aura)))?;
    if has_shield_counter(s, t, slot, cause) {
        options.push(Opt::Object(slot))?;
    }
    if let Some(by) = survival(s, t, permanent)?
        && !options.as_slice().contains(&Opt::Object(by))
    {
        options.push(Opt::Object(by))?;
    }
    if can_be_regenerated(s, t, permanent, cause.regeneration) {
        let mut plain = destroyed::regenerates_itself(s, t, slot);
        for then in s.regeneration_shields(permanent) {
            match then.map(|then| regeneration_shields::option(s, permanent, &then)) {
                None => plain = true,
                Some(shield) if options.as_slice().contains(&shield) => {}
                Some(shield) => options.push(shield)?,
            }
        }
        if plain {
            options.push(Opt::Done)?;
        }
    }
    Ok(options)
}

/// The object that stands for the first effect that removes the damage marked on `permanent` instead
/// of destroying it ([`vellum_card::effect::NextTime::SurviveDestruction`]): the card whose ability
/// made it while a player can see that, or else the permanent itself. The effect isn't
/// regeneration, so nothing that stops that stops it (see CR 614.8).
fn survival<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    permanent: Permanent<L>,
) -> Result<Option<L::Slot>, Full> {
    let Some(card) = s.survives_destruction(permanent) else {
        return Ok(None);
    };
    let shown = super::damage::shown_of(s, t, card, None)?;
    Ok(Some(shown.unwrap_or(permanent.slot())))
}

/// Whether the permanent in `slot` has a shield counter that would replace its destruction by
/// `cause` (see CR 122.1c).
fn has_shield_counter<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot, cause: Cause) -> bool {
    cause.by_effect
        && t.can(Capability::CounterReplacements)
        && !s.counters_of(slot, CounterKind::Shield).is_zero()
}

/// A replacement of a state-based destruction prevents a competing move to the
/// graveyard (see CR 614.8 and CR 702.89a).
pub(crate) fn saves_from_damage<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> Result<bool, Full> {
    let permanent = s.permanent_at(slot).expect("a loss replacement source");
    Ok(!replacements(s, t, permanent, Cause::DAMAGE)?.is_empty())
}

/// Whether an effect would replace the destruction of the permanent in `slot` by a spell or ability
/// that lets what it destroys regenerate as `regeneration` says. Nothing changes: this only asks
/// (see [CR 614.6]): "If an event is replaced, it never happens."
///
/// [CR 614.6]: https://yawgatog.com/resources/magic-rules/#R6146
pub(crate) fn saves_from_effect<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    regeneration: Regeneration,
) -> Result<bool, Full> {
    let Some(permanent) = s.permanent_at(slot) else {
        return Ok(false);
    };
    let cause = Cause {
        regeneration,
        by_effect: true,
    };
    Ok(!replacements(s, t, permanent, cause)?.is_empty())
}

/// How `option` of a permanent is remembered beside that permanent
/// ([`Pending::ReplaceDestruction`](crate::state::Pending::ReplaceDestruction)).
pub(crate) fn named<L: Layout>(option: Opt<L>) -> SavedBy<L> {
    if let Opt::Object(object) = option {
        SavedBy::Object(object)
    } else if let Opt::Player(player) = option {
        SavedBy::Player(player)
    } else {
        SavedBy::Regeneration
    }
}

/// The choice among `options` of the controller of the permanent in `slot`
/// ([`Purpose::Replace`]). Shields that keep different players decide who benefits and are no mere
/// order, so a choice with one is about the permanent, and a client that answers such orders itself
/// still asks it.
fn question<L: Layout>(
    s: &State<L>,
    slot: L::Slot,
    options: L::Queue<Opt<L>, OPTIONS>,
) -> Decision<L> {
    let keeps_players = (options.iter()).any(|option| matches!(option, Opt::Player(_)));
    let d = Decision::options(
        s.controller(slot),
        DecisionKind::ChooseObject,
        options,
        Prompt::new(Purpose::Replace),
    );
    if keeps_players {
        d.about(Bitboard::single(slot))
    } else {
        d
    }
}

/// A permanent whose destruction several effects would replace, and the choice among them.
pub(crate) struct Unresolved<L: Layout> {
    pub(crate) slot: L::Slot,
    pub(crate) decision: Decision<L>,
}

/// The next choice among several effects that would replace the state-based destruction of one
/// of `lethal`, in turn order of their controllers and then in battlefield order. None once `chosen` answers each.
#[cold]
#[inline(never)]
pub(crate) fn unresolved_destruction<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    lethal: Bitboard<L::Slot>,
    chosen: &[(L::Slot, SavedBy<L>)],
) -> Result<Option<Unresolved<L>>, Full> {
    for player in s.players_in_turn_order(s.players()) {
        for &slot in s.battlefield() {
            if !lethal.contains(slot)
                || s.controller(slot) != player
                || chosen.iter().any(|&(saved, _)| saved == slot)
            {
                continue;
            }
            let Some(permanent) = s.permanent_at(slot) else {
                continue;
            };
            let options = replacements(s, t, permanent, Cause::DAMAGE)?;
            if options.len() > 1 {
                let decision = question(s, slot, options);
                return Ok(Some(Unresolved { slot, decision }));
            }
        }
    }
    Ok(None)
}
