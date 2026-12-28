//! Delayed triggered abilities
//! ([CR 603.7](https://yawgatog.com/resources/magic-rules/#R6037)), and the reflexive ones
//! that follow their rules
//! ([CR 603.12](https://yawgatog.com/resources/magic-rules/#R60312)).
//!
//! Implements: CR 603.7, CR 603.12

use std::num::NonZeroU16;

use vellum_card::{Amount, Condition, Objects, Players, Trigger};

use vellum_kernel::Number as _;
use vellum_kernel::chosen::ChosenValue;

use crate::bitboard::Bitboard;
use crate::card::{AbilityIx, TriggerEvent};
use crate::continuous::layers;
use crate::filter::is_for;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::resolution::Resolution;
use crate::stack::trigger;
use crate::state::{
    AbilityRef, DelayedTrigger, Duration, ObjectRef, PendingTrigger, State, TriggerInfo,
    TriggeredAbility, TurnStep, Zone,
};
use crate::table::{Capability, GameTable};

pub(crate) mod per_counter;
pub(crate) mod returned;
mod with_player;
pub(crate) use with_player::with_player;

/// The delayed ability and its source as the spell or ability that creates it resolves
/// (see CR 603.7d and CR 603.7e).
pub fn source<L: Layout>(
    resolution: &Resolution<'_, L>,
    ability: AbilityIx,
) -> AbilityRef<L, TriggeredAbility> {
    source_of(resolution, TriggeredAbility::own(ability))
}

/// [`source`] for a delayed ability no face lists, as earthbend's.
pub(crate) fn source_of<L: Layout>(
    resolution: &Resolution<'_, L>,
    ability: TriggeredAbility,
) -> AbilityRef<L, TriggeredAbility> {
    let entry = &resolution.entry;
    // Text spliced onto a spell is its own card's, and so are its abilities (see CR 702.47c).
    let (card, face, _) = resolution.text();
    AbilityRef {
        source: entry.object(),
        card,
        face,
        ability,
        controller: entry.controller().into(),
    }
}

/// Drops unfired abilities whose stated turn has ended.
/// Under [CR 603.7b]: "A delayed triggered ability will trigger only once—the next time its
/// trigger event occurs—unless it has a stated duration, such as “this turn.”"
/// One that waits for its controller's next turn outlasts the turns of the other players before
/// it ([`waits_for_your_turn`]).
///
/// [CR 603.7b]: https://yawgatog.com/resources/magic-rules/#R6037b
pub(crate) fn end_turn<L: Layout>(s: &mut State<L>, t: &GameTable) {
    let (ending, active) = (s.turn().number(), s.turn().active());
    s.retain_delayed(|d| {
        d.turn.is_none_or(|turn| turn.get() > ending)
            || (d.of.controller.seat() != active
                && trigger::ability(t, &d.of)
                    .trigger()
                    .is_some_and(waits_for_your_turn))
    });
}

/// Whether a delayed ability's turn ([`DelayedTrigger::turn`]) is the earliest that may be its
/// controller's next one, and not the only turn it can trigger in: which turn that is depends
/// on the turns taken and skipped before it.
fn waits_for_your_turn(trigger: &Trigger) -> bool {
    trigger.next_turn && trigger.whose == Players::You
}

/// [`Effect::Delay`](vellum_card::Effect::Delay): "[When], [effect]", said by a resolving
/// spell or ability
/// ([CR 603.7a](https://yawgatog.com/resources/magic-rules/#R6037a)): "Delayed triggered
/// abilities are created during the resolution of spells or abilities". The number it
/// carries is settled now
/// (see [CR 608.2h](https://yawgatog.com/resources/magic-rules/#R6082h)): "the answer is
/// determined only once, when the effect is applied." So are the
/// objects the expression names, as they are now. An object an instruction before moved
/// is the new object it became
/// (see [CR 400.7](https://yawgatog.com/resources/magic-rules/#R4007)): "An object that moves
/// from one zone to another becomes a new object". It acts on nothing, so its outcome is
/// that of the instruction before it, as a reflexive ability's is: a second delayed ability reads
/// the same objects, "whenever you play a land or cast a spell this way, ... At the beginning of
/// the next end step, return the exiled cards".
///
/// "That artifact" of an ability that triggered as the artifact left the battlefield names no
/// current object. A delayed ability that copies it carries what it was there, whether its card
/// has moved on or it was a token that no longer exists (see [CR 608.2h]): "if it's no longer in
/// that zone ... the effect uses the object's last known information." So the copy has the
/// copiable values of what was sacrificed, not those of its card (see [CR 707.2]).
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
/// [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072
#[cold]
#[inline(never)]
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    ability: AbilityIx,
    carrying: Option<Amount>,
    object: Option<Objects>,
) -> Result<Outcome<L>, Full> {
    let amount = carrying.map_or(Ok(L::Count::default()), |carrying| {
        run.scene().amount(carrying)
    })?;
    if let Some(Objects::And(&first, &all)) = object
        && let of = source(run.resolution(), ability)
        && trigger::ability(run.game().table, &of).names_carried_part()
    {
        return in_order(run, of, amount, (first, all));
    }
    let objects = object.map_or(Bitboard::EMPTY, |objects| {
        // The cost already moved the paid card. Remember the new object (see CR 400.7j).
        let scene = run.scene();
        if let Objects::And(first, second @ Objects::Paid(_)) = objects {
            scene.objects(*first) | scene.paid_card(*second)
        } else if matches!(objects, Objects::Paid(_)) {
            scene.paid_card(objects)
        } else {
            scene.objects(objects)
        }
    });
    let objects = still_exiled(run, ability, objects);
    // "That creature" names what the instruction before acted on. If it acted on nothing there is
    // nothing the delayed ability could do later (see CR 603.7: "An effect may create a delayed
    // triggered ability that can do something at a later time."), so none is created:
    // "Sacrifice that creature at the beginning of the next end step" after no creature was put
    // onto the battlefield. So it is of what that instruction left out: "the chosen creature"
    // after "creatures other than the chosen creature get -2/-2", with no creature to choose.
    // A delay that names its object some other way, as Animate Dead's does, is created whatever
    // the object turns out to be.
    // "Their next upkeep" of "that card's owner" is likewise nobody's with no card: a token, or
    // a card that left the graveyard before this resolved.
    let mut of_an_owner = || {
        let table = run.game().table;
        let of = source(run.resolution(), ability);
        (trigger::ability(table, &of).trigger())
            .is_some_and(|t| t.whose == Players::OwnerOf(Objects::Carried))
    };
    if objects == Bitboard::EMPTY
        && (matches!(object, Some(Objects::Those | Objects::ExceptThose(_))) || of_an_owner())
    {
        return Ok(Outcome::NOTHING);
    }
    // The host may already be gone when the delay is created (see CR 608.2h).
    // Its old reference still identifies the Equipment attached as it left.
    let departed = if object == Some(Objects::TriggeredOn) && objects.is_empty() {
        run.scene().departed(Objects::TriggeredOn)
    } else {
        None
    };
    // "That player or planeswalker", of a target that may be either ([`Recipients::CARRIED_TARGET`]):
    // a player is no object, so the ability carries them as the player it is about.
    let to_player = match object {
        Some(Objects::Target(spec)) if objects.is_empty() => {
            run.scene().players(Players::Target(spec)).sole()
        }
        _ => None,
    };
    // Where that target is illegal by now there is nobody the ability could be about (see
    // CR 608.2b: "Illegal targets, if any, won't be affected by parts of a resolving spell's effect
    // for which they're illegal."), so none is created.
    let table = run.game().table;
    if to_player.is_none()
        && objects.is_empty()
        && let Some(Objects::Target(spec)) = object
        && (run.resolution().entry.ability_in(table))
            .and_then(|ability| ability.targets().get(spec.index()))
            .is_some_and(|spec| spec.kind.permanent_or_player())
    {
        return Ok(Outcome::NOTHING);
    }
    let copied = departed.and_then(|host| departed_x(run, host));
    // "Of that type" ([`Trigger::of_the_chosen_type`]): the ability keeps the type's number.
    let chosen = run.chosen_value();
    let added = run.outcome().number;
    let (game, resolution) = run.resolving();
    let of = source(resolution, ability);
    let waits_for_a_phase =
        (trigger::ability(game.table, &of).trigger()).is_some_and(|t| t.that_phase);
    let amount = if waits_for_a_phase {
        // "That combat" ([`Trigger::beginning_of_that_combat`]): the ability keeps the number of
        // the added phase's first step. If the instruction before added none there is no such
        // combat, and nothing to wait for.
        let added = u32::try_from(added.to_i64()).unwrap_or_default();
        let Some(phase) = game.state.first_step_of_added_combat(added) else {
            return Ok(run.outcome());
        };
        L::Count::try_from_i64(phase.into()).ok_or(Full::here())?
    } else if (trigger::ability(game.table, &of).trigger()).is_some_and(|t| t.chosen_type) {
        // With no type chosen there is nothing "that type" could mean, and nothing to wait for.
        let Some(value @ ChosenValue::CreatureType(_)) = chosen else {
            return Ok(run.outcome());
        };
        value.number().into()
    } else {
        amount
    };
    let turn = only_turn(game.state, trigger::ability(game.table, &of).trigger());
    if let Some(host) = departed {
        let ability = trigger::ability(game.table, &of);
        let x = copied.filter(|_| ability.copies_carried());
        let mut attachments = false;
        ability.walk(&mut |node| {
            attachments |= matches!(
                node,
                vellum_card::Node::Filter(vellum_card::Filter::AttachedTo(Objects::Carried))
            );
        });
        if x.is_some() || attachments {
            game.state
                .delay_trigger_on_departed(of, amount, (host, x), turn)?;
            return Ok(run.outcome());
        }
    }
    if let Some(player) = to_player {
        (game.state).delay_trigger_carrying_player(of, None, player, amount, turn)?;
        return Ok(run.outcome());
    }
    game.state
        .delay_trigger(game.sink, of, amount, objects, turn)?;
    Ok(run.outcome())
}

/// The only turn in which a delayed ability with `trigger` can trigger, or the earliest
/// ([`waits_for_your_turn`]), if it is limited to one. See CR 614.10a: "Anything scheduled for the
/// “next” occurrence of something waits for the first occurrence that isn’t skipped." Only a turn that
/// actually begins gets a number.
fn only_turn<L: Layout>(s: &State<L>, trigger: Option<&Trigger>) -> Option<NonZeroU16> {
    let trigger = trigger?;
    // CR 603.7b: "A delayed triggered ability will trigger only once". A restriction to this turn
    // also discards it at turn end if the event never happens.
    let now = s.turn().number();
    if trigger.this_turn {
        NonZeroU16::new(now)
    } else if trigger.next_turn {
        NonZeroU16::new(now + 1)
    } else {
        None
    }
}

/// [`instruction`] for an ability that names "that card" apart from "the other cards exiled this way"
/// ([`Objects::CarriedPart`]): it carries what `first` became, and then the rest of `all`. If this
/// effect did not exile the first, as when something else did in response, the ability could do
/// nothing, because the others return only if it does, so none is created.
#[cold]
#[inline(never)]
fn in_order<L: Layout>(
    run: &mut Run<'_, '_, L>,
    of: AbilityRef<L, TriggeredAbility>,
    amount: L::Count,
    (first, all): (Objects, Objects),
) -> Result<Outcome<L>, Full> {
    let scene = run.scene();
    let objects = scene.objects(all);
    let Some(first) = (scene.exiled_as(first)).filter(|&first| objects.contains(first)) else {
        return Ok(run.outcome());
    };
    let game = run.game();
    let turn = only_turn(game.state, trigger::ability(game.table, &of).trigger());
    (game.state).delay_trigger_in_order(of, amount, (first, objects), turn)?;
    Ok(run.outcome())
}

/// `objects`, what the delayed ability `ability` is to carry. Of one that lasts "for as long as any
/// of those cards remain exiled", those that reached exile, and no token (see CR 111.6), so with
/// none of them there is no time for the ability to last.
fn still_exiled<L: Layout>(
    run: &mut Run<'_, '_, L>,
    ability: AbilityIx,
    objects: Bitboard<L::Slot>,
) -> Bitboard<L::Slot> {
    let table = run.game().table;
    if !table.can(Capability::DelaysWhileExiled)
        || !lasts_while_exiled(table, &source(run.resolution(), ability))
    {
        return objects;
    }
    let s = run.state();
    objects.filter(|slot| s.object(slot).zone() == Zone::Exile && !s.object(slot).is_token())
}

/// Whether `of` is a delayed ability that lasts "for as long as any of those cards remain exiled"
/// ([`vellum_card::Duration::WhileAnyCarriedExiled`]).
fn lasts_while_exiled<L: Layout>(t: &GameTable, of: &AbilityRef<L, TriggeredAbility>) -> bool {
    (trigger::ability(t, of).trigger())
        .is_some_and(|t| t.until == Some(vellum_card::Duration::WhileAnyCarriedExiled))
}

/// Ends each ability that lasts "for as long as any of those cards remain exiled" and carries none
/// that is still in exile, before the event of a step is matched: its duration is over, so it never
/// triggers again (see CR 603.7b). A card that left exile is a new object, wherever it is now (see
/// CR 400.7).
fn end_with_none_exiled<L: Layout>(s: &mut State<L>, t: &GameTable) {
    let over: Vec<_> = (s.delayed().iter())
        .filter(|d| lasts_while_exiled(t, &d.of))
        .filter(|d| {
            let alone = d.info.object.is_some_and(|object| {
                s.is_current(object) && s.object(object.slot).zone() == Zone::Exile
            });
            let group = d.info.carries_group()
                && (s.carried_group(d.info)).any(|slot| s.object(slot).zone() == Zone::Exile);
            !alone && !group
        })
        .copied()
        .collect();
    if !over.is_empty() {
        s.retain_delayed(|d| !over.contains(d));
    }
}

/// The X the departed permanent remembered, if its last-known information was kept. An ability that triggered as the
/// permanent left keeps that X as its amount (`trigger::look_back`); the amount of any other is
/// its event's.
#[cold]
#[inline(never)]
fn departed_x<L: Layout>(run: &mut Run<'_, '_, L>, object: ObjectRef<L>) -> Option<L::Count> {
    let table = run.game().table;
    run.state().last_known(object)?;
    let entry = &run.resolution().entry;
    let looked_back = (entry.ability_in(table))
        .and_then(vellum_card::Ability::trigger)
        .is_some_and(Trigger::is_departure);
    let x = if looked_back {
        entry.info()?.amount
    } else {
        L::Count::default()
    };
    Some(x)
}

/// [`Effect::GrantTrigger`](vellum_card::Effect::GrantTrigger): "Until [duration], whenever
/// [event], [effect]", said by a resolving spell or ability: a delayed triggered ability with a
/// stated duration ([CR 603.7b]): "A delayed triggered ability will trigger only once—the next
/// time its trigger event occurs—unless it has a stated duration, such as “this turn.”" It
/// waits in the delayed-trigger store with no expiry of its own: it triggers on every event its
/// trigger matches (`trigger::delayed`), and [`expire`] removes it as its duration ends. It acts
/// on nothing, so its outcome is nothing.
///
/// "Whenever a creature with the chosen name ..." ([`Trigger::with_the_chosen_name`]) carries
/// the number of the name this resolution chose, which the matcher compares and no later
/// choice changes.
///
/// An ability about `player` ([`vellum_card::effect::build::grant_trigger_about`]) carries that
/// player, fixed now. An illegal target names no player, so nothing is created (see CR 608.2b).
/// One for that player's next step or spell ([`vellum_card::effect::build::delay_about`]) has no
/// duration, and [`fire_step`] or `trigger::delayed` ends it as it triggers. Several players each
/// get an ability of their own, so "when each opponent casts their first spell of the game"
/// triggers once for each.
///
/// [CR 603.7b]: https://yawgatog.com/resources/magic-rules/#R6037b
/// [`Trigger::with_the_chosen_name`]: vellum_card::Trigger::with_the_chosen_name
#[cold]
#[inline(never)]
pub(crate) fn grant<L: Layout>(
    run: &mut Run<'_, '_, L>,
    ability: AbilityIx,
    player: Option<Players>,
) -> Result<Outcome<L>, Full> {
    if let Some(players) = player {
        for seat in run.in_turn_order(players) {
            let (game, resolution) = run.resolving();
            let of = source(resolution, ability);
            game.state.delay_trigger_about(of, seat)?;
        }
        return Ok(Outcome::NOTHING);
    }
    let name = run.chosen_name_number();
    let (game, resolution) = run.resolving();
    let mut of = source(resolution, ability);
    trigger::name_one_token(game, &mut of)?;
    let named = trigger::ability(game.table, &of)
        .trigger()
        .is_some_and(|trigger| trigger.chosen_name);
    let carried = if named {
        name.into()
    } else {
        L::Count::default()
    };
    game.state
        .delay_trigger(game.sink, of, carried, Bitboard::EMPTY, None)?;
    Ok(Outcome::NOTHING)
}

/// Removes the delayed abilities whose stated duration ([`Trigger::until`]) is `ended`, as the
/// continuous effects of that duration end ([`State::expire`]): "until end of turn" in the
/// cleanup step, and "until your next turn" as the next turn of the ability's controller
/// begins (see CR 603.7b, and see CR 611.2a).
///
/// [`Trigger::until`]: vellum_card::Trigger::until
#[cold]
#[inline(never)]
pub(crate) fn expire<L: Layout>(s: &mut State<L>, t: &GameTable, ended: Duration) {
    s.retain_delayed(|d| {
        let Some(until) = trigger::ability(t, &d.of).trigger().and_then(|t| t.until) else {
            return true;
        };
        // No turn or step ends it ([`end_with_none_exiled`]).
        if until == vellum_card::Duration::WhileAnyCarriedExiled {
            return true;
        }
        let lasts = match until {
            vellum_card::Duration::EndOfTurn => Duration::EndOfTurn,
            vellum_card::Duration::UntilYourNextTurn => {
                Duration::until_your_next_turn(d.of.controller.seat())
            }
            vellum_card::Duration::UntilYourNextUpkeep => {
                Duration::until_your_next_upkeep(d.of.controller.seat())
            }
            vellum_card::Duration::UntilYourNextEndStep => {
                Duration::until_your_next_end_step(d.of.controller.seat())
            }
            vellum_card::Duration::Indefinite => Duration::Indefinite,
            // Its last turn is not known until it begins ([`begin_last_turn`]), and it ends
            // in that turn's cleanup step.
            vellum_card::Duration::EndOfYourNextTurn if d.turn.is_some() => Duration::EndOfTurn,
            vellum_card::Duration::EndOfYourNextTurn => {
                Duration::end_of_your_next_turn(d.of.controller.seat())
            }
            // The definition check refuses these.
            duration @ (vellum_card::Duration::WhileControlled
            | vellum_card::Duration::WhileAttached
            | vellum_card::Duration::EndOfCombat
            | vellum_card::Duration::ControllersNextCombat
            | vellum_card::Duration::UntilAnotherExiledWithThis
            | vellum_card::Duration::UntilThisCardCastFromExile
            | vellum_card::Duration::UntilNextEndStep
            | vellum_card::Duration::EndOfTheirNextTurn
            | vellum_card::Duration::UntilTheirNextTurn(_)
            | vellum_card::Duration::WhileMonarch(_)
            | vellum_card::Duration::DuringTheirNextTurn
            | vellum_card::Duration::WhileAffectedHas(_)
            | vellum_card::Duration::WhileAffectedTapped
            | vellum_card::Duration::WhileAffectedMatches(_)
            | vellum_card::Duration::UntilTurnedFaceDown
            | vellum_card::Duration::WhileAnyCarriedExiled
            | vellum_card::Duration::WhileAttachedToIt(_)
            | vellum_card::Duration::WhileSource(_)) => crate::interpret::no_primitive(&duration),
        };
        lasts != ended
    });
}

/// As a turn of `active` begins, marks that turn as the last one of each delayed ability of
/// theirs that lasts "until the end of your next turn" and was waiting for it (see CR 611.2a).
/// Until then such an ability has no turn of its own and triggers in every turn.
#[cold]
#[inline(never)]
pub(crate) fn begin_last_turn<L: Layout>(s: &mut State<L>, t: &GameTable, active: Seat) {
    s.begin_last_delayed_turn(|d| {
        d.turn.is_none()
            && d.of.controller.seat() == active
            && trigger::ability(t, &d.of).trigger().and_then(|t| t.until)
                == Some(vellum_card::Duration::EndOfYourNextTurn)
    });
}

/// [`Effect::Reflexive`](vellum_card::Effect::Reflexive): "When [something happens] this way,
/// [effect]", said by a resolving spell or ability: a reflexive triggered ability
/// ([CR 603.12]): "These reflexive triggered abilities follow the rules for delayed triggered
/// abilities (see rule 603.7), except that they're checked immediately after being created and
/// trigger based on whether the trigger event or events occurred earlier during the resolution
/// of the spell or ability that created them." So its condition is read now, of what the
/// instructions before did, and if it holds the ability waits at once with the other triggers,
/// with the controller and source a delayed ability has (CR 603.7d, CR 603.7e). It is put on
/// the stack the next time a player would receive priority and chooses its targets then, and
/// one with no legal target is removed from the stack (see [CR 603.3d]): "If a choice is required
/// when the triggered ability goes on the stack but no legal choices can be made for it ...
/// the ability is simply removed from the stack." The number it carries, as "up to that many
/// target creatures" reads it, is settled now, like a delayed ability's (see [CR 608.2h]):
/// "the answer is determined only once, when the effect is applied." It does nothing itself, so
/// its outcome is that of the instruction before it, which a second reflexive ability reads:
/// "When you win the flip, ... When you lose the flip, ...".
///
/// A spell the ability triggered on that has left the stack, as one countered in response to
/// a cast trigger, has no object to carry. The reflexive ability names the spell it was, to
/// read its last known information (see [CR 608.2h]): "if it's no longer in that zone ...
/// the effect uses the object's last known information."
///
/// [CR 603.12]: https://yawgatog.com/resources/magic-rules/#R60312
/// [CR 603.3d]: https://yawgatog.com/resources/magic-rules/#R6033d
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
#[cold]
#[inline(never)]
pub(crate) fn reflexive<L: Layout>(
    run: &mut Run<'_, '_, L>,
    condition: Option<Condition>,
    ability: AbilityIx,
    carrying: Option<&'static Amount>,
    object: Option<&'static Objects>,
) -> Result<Outcome<L>, Full> {
    let carried = object.map_or(Bitboard::EMPTY, |&object| run.scene().objects(object));
    let departed = match object {
        Some(Objects::TriggeredOn) if carried.is_empty() => (run.resolution().entry.info())
            .and_then(|info| info.object)
            .filter(|&spell| run.state().departed_spell(spell).is_some()),
        _ => None,
    };
    let (game, resolution) = run.resolving();
    let of = source(resolution, ability);
    if condition.is_some() || trigger::ability(game.table, &of).condition().is_some() {
        // The conditions read the layers, which the instructions before (an exile out of a
        // graveyard that a permanent reads, say) may have made stale, so they are brought up
        // to date first, as `Run::remember` does before it reads a controller.
        layers::refresh(game.state, game.table, game.sink)?;
    }
    let occurrences = match condition {
        // A condition naming what the previous instruction acted on describes an event for
        // each matching object. Token-creation replacements can change that set or its size.
        Some(Condition::Is(Objects::Those, filter)) => {
            let matching = run
                .scene()
                .objects(Objects::Matching(&Objects::Those, filter));
            run.state().count_objects(matching)
        }
        // Once for each counter the instruction before put (see CR 603.12a).
        Some(Condition::DidEach) => {
            vellum_kernel::UnsignedNumber::to_u64(run.scene().amount(Amount::ThatMany)?)
        }
        Some(condition) => u64::from(run.scene().try_holds(&condition)?),
        None => 1,
    };
    let info = match carrying {
        Some(carrying) if occurrences > 0 => TriggerInfo {
            amount: run.scene().amount(*carrying)?,
            ..TriggerInfo::default()
        },
        _ => TriggerInfo::default(),
    };
    // "That player" in a reflexive ability, as in "each creature that player controls" or
    // "from that player's graveyard", is the player of the ability that made it.
    let info = if occurrences > 0 {
        let player = run.scene().that_player();
        TriggerInfo::new(info.object, player, info.amount)
    } else {
        info
    };
    let game = run.game();
    let info = if occurrences > 0 {
        let mut info = game.state.carry(info, carried)?;
        info.object = info.object.or(departed);
        info
    } else {
        info
    };
    for _ in 0..occurrences {
        let reflexive = PendingTrigger {
            of,
            info,
            words: None,
            batch: Default::default(),
        };
        // See CR 603.4: "The ability triggers only if it is; otherwise it does nothing."
        // The intervening condition belongs to the reflexive ability itself.
        trigger::enqueue_reflexive(game.state, game.table, reflexive)?;
    }
    Ok(run.outcome())
}

/// Has the reflexive ability `ability` of a prevention shield just made
/// ([`Effect::PreventDamage`](vellum_card::Effect::PreventDamage)'s `then`) wait for the shield
/// to prevent damage. It waits as a delayed ability of this turn, so it keeps the source and
/// controller a reflexive ability has (see CR 603.7d and CR 603.12), and ends with the shield at
/// end of turn ([`end_turn`]). No event matches it but [`fire_on_prevention`].
#[cold]
#[inline(never)]
pub(crate) fn wait_for_prevention<L: Layout>(
    run: &mut Run<'_, '_, L>,
    ability: AbilityIx,
) -> Result<(), Full> {
    let (game, resolution) = run.resolving();
    let of = source(resolution, ability);
    let turn = NonZeroU16::new(game.state.turn().number());
    game.state
        .delay_trigger(game.sink, of, L::Count::default(), Bitboard::EMPTY, turn)
}

/// "When damage is prevented this way": fires the ability that waits for a shield that the card
/// `card` gave `player`, once the shield has prevented `amount` damage from `source`
/// (see [CR 615.5]): "The prevention takes place at the time the original event would have happened;
/// the rest of the effect takes place immediately afterward." The ability carries the amount,
/// and its "that source's controller" is the source's controller now. One shield fires one
/// ability: of two copies of a spell by one player the abilities are alike, and either may
/// answer for either shield.
///
/// [CR 615.5]: https://yawgatog.com/resources/magic-rules/#R6155
#[cold]
#[inline(never)]
pub(crate) fn fire_on_prevention<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    (card, player): (L::Card, Seat),
    source: crate::state::ObjectRef<L>,
    amount: L::Count,
) -> Result<(), Full> {
    // A shield prevents damage only from a source that is still the object it was chosen as.
    let controller = s.controller_or_owner(source.slot).unwrap_or(player);
    let mut fired = false;
    s.fire_delayed_with(
        |d| {
            let waits = !fired
                && d.of.card == card
                && d.of.controller.seat() == player
                && (trigger::ability(t, &d.of).trigger())
                    .is_some_and(|trigger| trigger.event == TriggerEvent::Reflexive);
            fired |= waits;
            waits.then(|| TriggerInfo::new(Some(source), controller, amount))
        },
        |_| false,
    )
}

/// Each earthbend waits for the same land independently (see CR 701.66a, quoted below).
fn fire_earthbend<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    object: ObjectRef<L>,
    to: Zone,
    silent: bool,
) -> Result<(), Full> {
    let left = object.slot;
    let earthbent =
        |d: &DelayedTrigger<L>| d.of.ability.is_earthbend() && d.info.object == Some(object);
    if !s.delayed().iter().any(earthbent) {
        return Ok(());
    }
    if !silent && matches!(to, Zone::Graveyard | Zone::Exile) {
        // A token ceases to exist before the trigger goes on the stack (see CR 704.5d:
        // "If a token is in a zone other than the battlefield, it ceases to exist.").
        // Keep the public name for the stack in the trigger's unused amount. A face-down
        // permanent has no copiable name (see CR 708.2a), so its hidden card stays private.
        let kept = t
            .permanent_name_to_keep(s.copiable(left).name(t))
            .unwrap_or(0);
        let amount = L::Count::try_from_u64(u64::from(kept)).ok_or(Full::here())?;
        let card = s.moved_ref(left);
        s.fire_delayed_with(
            |d| {
                earthbent(d).then_some(TriggerInfo {
                    object: Some(card),
                    amount,
                    ..d.info
                })
            },
            |_| false,
        )?;
    } else {
        s.retain_delayed(|d| !earthbent(d));
    }
    Ok(())
}

/// Fires the delayed triggers that wait for their own source to leave the battlefield, of the
/// permanents of one event about to leave it: each once ([CR 603.7b]): "A delayed triggered
/// ability will trigger only once—the next time its trigger event occurs". It keeps the object
/// it carries.
///
/// It also fires or ends earthbend's (see [CR 701.66a]): "When that land dies or is put into
/// exile, return it to the battlefield tapped under your control." Each of a land's fires as it
/// goes to a graveyard or exile, and carries the card the land becomes there, which the
/// ability can find (see [CR 400.7e]): "Abilities that trigger when an object moves from one
/// zone to another ... can find the new object that it became in the zone it moved to when the
/// ability triggered, if that zone is a public zone." If that card moves on before the ability
/// resolves, or is a token that ceases to exist, the ability finds nothing (see CR 603.7c).
/// A land going anywhere else never triggers it, so the ability ends with it.
///
/// [CR 603.7b]: https://yawgatog.com/resources/magic-rules/#R6037b
/// [CR 701.66a]: https://yawgatog.com/resources/magic-rules/#R70166a
/// [CR 400.7e]: https://yawgatog.com/resources/magic-rules/#R4007e
#[cold]
#[inline(never)]
pub(crate) fn fire_on_leaving<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    leaving: impl Iterator<Item = (L::Slot, Zone)>,
) -> Result<(), Full> {
    for (left, to) in leaving {
        let object = s.object_ref(left);
        let silent = trigger::death_is_silent(s, t, left, to);
        fire_earthbend(s, t, object, to, silent)?;
        let idle: Vec<_> = (s.delayed().iter())
            .filter(|d| returned::waits_for_nothing(s, t, d, object))
            .copied()
            .collect();
        if !idle.is_empty() {
            s.retain_delayed(|d| !idle.contains(d));
        }
        let controller = s.controller(left);
        let owner = s.object(left).owner().unwrap_or(controller);
        // An ability about several objects, as "that token" with the card that waits for it,
        // or two such tokens: the first of them to leave triggers it, and only once (see
        // CR 603.7b: "A delayed triggered ability will trigger only once—the next time its
        // trigger event occurs—unless it has a stated duration, such as “this turn.”").
        let grouped: Vec<_> = (s.delayed().iter())
            .filter(|d| d.info.carries_group() && s.carried_group(d.info).contains(left))
            .copied()
            .collect();
        let due = |d: &DelayedTrigger<L>| {
            if d.of.ability.is_earthbend() {
                return false;
            }
            let Some(trigger) = trigger::ability(t, &d.of).trigger() else {
                return false;
            };
            // See CR 700.4: "The term dies means 'is put into a graveyard from the
            // battlefield.'" Match the object as it leaves. Even with time left in the
            // turn it cannot leave twice (see CR 400.7: "An object that moves from one
            // zone to another becomes a new object"). "When it dies under your control" asks who
            // controls it just before it leaves (see CR 603.10a), and not what it is then: the
            // subject's filter only names it. "Is put into your graveyard" asks for its owner
            // instead (see CR 404.1).
            if matches!(trigger.subject, vellum_card::Subject::Carried(_)) {
                let buried = trigger.event.to_graveyard_from_battlefield();
                let whose = if buried { owner } else { controller };
                (d.info.object == Some(object) || grouped.contains(d))
                    && (trigger.event == TriggerEvent::Leaves
                        || (matches!(to, Zone::Graveyard | Zone::Exile)
                            && trigger.event == TriggerEvent::DiesOrExiled)
                        || (to == Zone::Graveyard
                            && (buried || trigger.event == TriggerEvent::Dies)))
                    // Last: of an ability that watches the object attack, it names who is attacked.
                    && is_for(&trigger.whose, whose, d.of.controller.seat())
            } else {
                d.of.source == Some(object) && trigger.is_this(TriggerEvent::Leaves)
            }
        };
        // A silenced ability cannot see this object leave again (see CR 400.7).
        if silent {
            s.retain_delayed(|d| !due(d));
        } else {
            s.fire_delayed(due)?;
        }
    }
    Ok(())
}

/// Whether `d` is an ability of "that combat" ([`Trigger::beginning_of_that_combat`]).
fn waits_for_added_phase<L: Layout>(t: &GameTable, d: &DelayedTrigger<L>) -> bool {
    (trigger::ability(t, &d.of).trigger()).is_some_and(|trigger| trigger.that_phase)
}

/// Whether the phase an ability of "that combat" ([`Trigger::beginning_of_that_combat`]) waits for
/// is still to come. The ability carries the number of the phase's first step.
fn phase_lies_ahead<L: Layout>(s: &State<L>, d: &DelayedTrigger<L>) -> bool {
    u32::try_from(d.info.amount.to_i64()).is_ok_and(|step| s.step_lies_ahead(step))
}

/// Drops each ability of "that combat" whose combat was skipped, as the turn is about to take its
/// next step: it was removed from the turn's plan and never began (see [CR 614.10a]).
///
/// [CR 614.10a]: https://yawgatog.com/resources/magic-rules/#R61410a
#[cold]
#[inline(never)]
pub(crate) fn drop_skipped_phases<L: Layout>(s: &mut State<L>, t: &GameTable) {
    let skipped: Vec<_> = (s.delayed().iter())
        .filter(|d| waits_for_added_phase(t, d) && !phase_lies_ahead(s, d))
        .copied()
        .collect();
    if !skipped.is_empty() {
        s.retain_delayed(|d| !skipped.contains(d));
    }
}

/// Fires the delayed triggers waiting for this step, each once ([CR 603.7b]) "unless it has a
/// stated duration": "at the beginning of each combat this turn" waits on for the turn's next
/// combat, until [`expire`] ends it.
/// Each step occurrence has its own beginning event. A trigger created during one
/// occurrence can fire at the next occurrence of the same step.
///
/// [CR 603.7b]: https://yawgatog.com/resources/magic-rules/#R6037b
pub(crate) fn fire_step<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    step: TurnStep,
    active: Seat,
) -> Result<(), Full> {
    let turn = s.turn().number();
    if t.can(Capability::DelaysWhileExiled) {
        end_with_none_exiled(s, t);
    }
    // "At the beginning of that player's next end step", said of the owner of the card an ability
    // carries: the others wait. A token has ceased to exist and has no owner, so its ability waits
    // for nobody.
    let waiting = s.delayed().iter().filter_map(|d| {
        let whose = trigger::ability(t, &d.of).trigger()?.whose;
        let object = d
            .info
            .object
            .filter(|_| whose == Players::OwnerOf(Objects::Carried))?;
        let owner = s.object(object.slot).owner()?;
        (owner != active).then_some(object.slot)
    });
    let others: Bitboard<L::Slot> = waiting.collect();
    // The combats still to come that abilities of "that combat" wait for.
    let later: Vec<L::Count> = (t
        .can(Capability::WaitsForAddedCombat)
        .then(|| s.delayed().iter()))
    .into_iter()
    .flatten()
    .filter(|d| waits_for_added_phase(t, d) && phase_lies_ahead(s, d))
    .map(|d| d.info.amount)
    .collect();
    let due = |d: &DelayedTrigger<L>| match trigger::ability(t, &d.of).trigger() {
        Some(trigger) if trigger.delayed => {
            // "That combat" is the one beginning now once its first step has been taken from the
            // turn's plan: one that was skipped has no ability left ([`drop_skipped_phases`]).
            !(trigger.that_phase && later.contains(&d.info.amount))
                && d.turn.is_none_or(|due| {
                    turn == due.get() || (turn > due.get() && waits_for_your_turn(trigger))
                })
                && matches!(
                    vellum_kernel::listener::ClassifiedTrigger::classify(trigger.event),
                    Ok(vellum_kernel::listener::ClassifiedTrigger::Step(kind))
                        if trigger::begins(kind, step, || false)
                )
                && if trigger.whose == Players::ThatPlayer {
                    // "That player's next end step": the player it carries ([`grant`]).
                    active == d.info.player()
                } else if trigger.whose == Players::OwnerOf(Objects::Carried) {
                    (d.info.object).is_none_or(|carried| !others.contains(carried.slot))
                } else {
                    is_for(&trigger.whose, active, d.of.controller.seat())
                }
        }
        _ => unreachable!("a delayed trigger's ability is a delayed one"),
    };
    let lasts = |d: &DelayedTrigger<L>| {
        (trigger::ability(t, &d.of).trigger()).is_some_and(|trigger| trigger.until.is_some())
    };
    // "At the beginning of each player's upkeep, that player returns one of the exiled cards they
    // own": the player whose step it is. The handle of a group takes the player's place, so what
    // reads such a group finds the active player instead (`Scene::event_player`).
    let info = |d: &DelayedTrigger<L>| {
        if !t.can(Capability::DelaysWhileExiled)
            || d.info.carries_group()
            || !lasts_while_exiled(t, &d.of)
        {
            d.info
        } else {
            TriggerInfo::new(d.info.object, active, d.info.amount)
        }
    };
    s.fire_delayed_with(|d| due(d).then(|| info(d)), lasts)
}
