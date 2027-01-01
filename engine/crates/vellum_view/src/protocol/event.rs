//! The game events a view carries, built from the engine's events.

use super::build::object_showing;
use super::stack::Announced;
use super::{
    GameEvent, ObjectId, ObjectRecord, ObjectView, StackItem, TargetRef, ZoneName, side, slots,
    stack_item, stack_item_cast, stack_item_read,
};
use crate::protocol::{CounterAction, SeenCard};
use crate::script::{AffectTone, Copied, Heard, Move, Said, Subject};
use vellum_engine::card::{TriggerEvent, Words};
use vellum_engine::event::{Event, Impact, Recipient};
use vellum_engine::stacks::TokenMultiplicity as _;
use vellum_engine::state::{self, StackEntry};
use vellum_engine::{GameTable, Layout, Number as _, Observation, Relayout, SlotId, SlotPlace};

/// What damage was dealt to, as the viewer names it.
pub(super) fn recipient<L: Layout>(obs: Observation<'_, L>, to: Recipient<L>) -> TargetRef {
    match to {
        Recipient::Player(player) => TargetRef::Player {
            player: side(obs, player),
        },
        Recipient::Permanent(o) => TargetRef::Object {
            slot: ObjectId(o.slot.num()),
        },
    }
}

/// An [`Event::Ability`] as the viewer of `obs` is told it: as the stack showed it, its text
/// read through `words` when the event's tag said them.
fn ability_event<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    e: &Event<L>,
    words: Option<Words>,
) -> GameEvent {
    let Event::Ability { entry } = e else {
        unreachable!("an ability's event");
    };
    let words = words.unwrap_or_else(|| obs.entry_words(entry));
    GameEvent::Ability {
        item: stack_item_read(t, obs, entry, words),
        loyalty: entry.ability_in(t).and_then(|a| {
            let cost = a.cost();
            // The X of "−X" is announced before the ability's event.
            let printed = (cost.loyalty_change().map(i64::from))
                .or_else(|| cost.is_loyalty().then(|| -entry.x.to_i64()))?;
            // The player is told the total paid, with what is added to it (see CR 606.5).
            let added = entry.object().map_or(0, |source| {
                vellum_engine::loyalty_added(obs.shown(), t, entry.controller(), source.slot)
            });
            let total = printed.saturating_add(added);
            i8::try_from(total.clamp(i8::MIN.into(), i8::MAX.into())).ok()
        }),
    }
}

/// The spell an [`Event::Cast`] put on the stack, as the stack showed it then. Its card is
/// public on the stack ([CR 601.2a](https://yawgatog.com/resources/magic-rules/#R6012a): "a
/// player first moves that card ... from where it is to the stack"), and `obs` names it while
/// it stays public.
fn cast_item<L: Layout>(t: &GameTable, obs: Observation<'_, L>, e: &Event<L>) -> StackItem {
    let Event::Cast {
        spell,
        controller,
        targets,
        x,
        costs,
        flashback,
        replicates,
        assisted,
        ..
    } = e.clone()
    else {
        unreachable!("a cast's event");
    };
    // A spell gone back to a hidden zone since (bounced to its owner's hand) keeps its slot,
    // its targets and X; the costs its card was cast with are its card's to say.
    let (card, face, costs) = match obs.card(spell.slot) {
        Some(card) => (card, obs.object(spell.slot).face(), costs),
        None => Default::default(),
    };
    let entry = StackEntry {
        item: state::StackItem::Spell {
            object: spell,
            controller,
            card,
            face,
            costs,
            paid: None,
        },
        targets,
        x,
        words: state::AS_PRINTED,
        spent: Default::default(),
        batch: Default::default(),
        modes: state::TriggerModes::default(),
    };
    let words = obs.entry_words(&entry);
    let known = obs.card(spell.slot).is_some();
    stack_item_cast(
        t,
        obs,
        &entry,
        flashback && known,
        Some(Announced {
            repeated: vellum_engine::UnsignedNumber::to_u64(replicates),
            assisted: if known { assisted } else { 0 },
        }),
        words,
    )
}

/// The [`GameEvent::CommanderDamage`]s that follow the [`GameEvent::Damage`] of `e`, when `e` is
/// combat damage to a player from a commander ([CR 903.10a]): one for each commander card of
/// the permanent.
///
/// [CR 903.10a]: https://yawgatog.com/resources/magic-rules/#R90310a
fn commander_hits<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    e: &Event<L>,
) -> Vec<GameEvent> {
    let &Event::Damage {
        source,
        to: Recipient::Player(player),
        amount,
        combat: true,
        ..
    } = e
    else {
        return Vec::new();
    };
    (obs.shown().commanders_in(source.slot))
        .map(|card| GameEvent::CommanderDamage {
            player: side(obs, player),
            from: object_showing(t, obs, card),
            amount: vellum_engine::UnsignedNumber::to_u64(amount),
        })
        .collect()
}

/// An [`Event::CountersAdded`] or [`Event::CountersRemoved`] as the viewer is told it.
fn counters_event<L: Layout>(e: &Event<L>) -> GameEvent {
    match *e {
        Event::CountersAdded {
            object,
            kind,
            amount,
            action,
            by: _,
        } => GameEvent::CountersAdded {
            slot: ObjectId(object.slot.num()),
            counter: kind.into(),
            amount: vellum_engine::UnsignedNumber::to_u64(amount),
            action: match action {
                vellum_engine::event::CounterAction::Plain => CounterAction::Plain,
                vellum_engine::event::CounterAction::Amass => CounterAction::Amass,
                vellum_engine::event::CounterAction::Earthbend => CounterAction::Earthbend,
            },
        },
        Event::CountersRemoved {
            object,
            kind,
            amount,
            ..
        } => GameEvent::CountersRemoved {
            slot: ObjectId(object.slot.num()),
            counter: kind.into(),
            amount: vellum_engine::UnsignedNumber::to_u64(amount),
        },
        _ => unreachable!("a counters event"),
    }
}

/// An [`Event::Mana`] as the viewer of `obs` is told it: who made it, from what, all public
/// ([CR 605.3b](https://yawgatog.com/resources/magic-rules/#R6053b): a mana ability
/// "resolves immediately after it is activated", in view of both players).
fn mana_event<L: Layout>(obs: Observation<'_, L>, e: &Event<L>) -> GameEvent {
    let &Event::Mana {
        player,
        source,
        color,
        amount,
        ..
    } = e
    else {
        unreachable!("a mana event")
    };
    GameEvent::Mana {
        player: side(obs, player),
        source: source.map(|o| ObjectId(o.slot.num())),
        color: color.into(),
        amount: vellum_engine::UnsignedNumber::to_u64(amount),
    }
}

fn block_event<L: Layout>(obs: Observation<'_, L>, e: &Event<L>) -> GameEvent {
    let Event::Block {
        player,
        blocker,
        attacker,
        ..
    } = *e
    else {
        unreachable!("a block")
    };
    GameEvent::Block {
        player: side(obs, player),
        blocker: ObjectId(blocker.slot.num()),
        attacker: ObjectId(attacker.slot.num()),
    }
}

fn library_event<L: Layout>(obs: Observation<'_, L>, e: &Event<L>) -> GameEvent {
    let side = |p| side(obs, p);
    match *e {
        Event::Draw { player, cards } => GameEvent::Draw {
            player: side(player),
            cards: vellum_engine::UnsignedNumber::to_u64(cards),
            slots: None,
        },
        Event::Scry {
            player,
            top,
            bottom,
        } => GameEvent::Scry {
            player: side(player),
            top: u32::try_from(vellum_engine::Number::to_i64(top)).unwrap_or(u32::MAX),
            bottom: u32::try_from(vellum_engine::Number::to_i64(bottom)).unwrap_or(u32::MAX),
        },
        Event::Surveil {
            player,
            top,
            graveyard,
        } => GameEvent::Surveil {
            player: side(player),
            top: u32::try_from(vellum_engine::Number::to_i64(top)).unwrap_or(u32::MAX),
            graveyard: u32::try_from(vellum_engine::Number::to_i64(graveyard)).unwrap_or(u32::MAX),
        },
        Event::TopOrBottom { player, from_top } => GameEvent::TopOrBottom {
            player: side(player),
            from_top,
        },
        Event::LibraryShuffled { player } => GameEvent::LibraryShuffled {
            player: side(player),
        },
        Event::LibraryCardPlacedOnTop { player, slot } => GameEvent::LibraryCardPlacedOnTop {
            player: side(player),
            slot: ObjectId(slot.num()),
        },
        _ => unreachable!("not a library event"),
    }
}

/// Combine the individual public handles with the draw count the rules listen to. `said`
/// is what the engine said of each of `events` ([`crate::script::Names::follow`]), or empty
/// where nobody followed them, as for a view built from a position alone.
pub(super) fn game_events<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    events: &[Event<L>],
    said: &[Said],
) -> Vec<GameEvent> {
    let mut drawn = Vec::new();
    events
        .iter()
        .enumerate()
        .flat_map(|(i, e)| {
            let hits = commander_hits(t, obs, e);
            let told = (|| {
                if let Event::DrawCard { slot } = e {
                    drawn.push(ObjectId(slot.num()));
                    return None;
                }
                // Said for whoever follows the stack through the events, which a seat's screen
                // does ([`heard`]): a view shows the stack itself.
                if let Event::StackArrival { .. }
                | Event::StackDeparture { .. }
                | Event::ManaTapPayment { .. }
                | Event::TurnPlanChanged(_)
                | Event::GameRestarted = e
                {
                    return None;
                }
                if let Event::LookedAt(look) = e
                    && !look.visible_to(obs.viewer())
                {
                    return None;
                }
                let mut event = match e {
                    Event::Ability { .. } => ability_event(t, obs, e, said.get(i).map(|s| s.words)),
                    _ => game_event(t, obs, e),
                };
                if let GameEvent::Draw { slots, .. } = &mut event {
                    *slots = (!drawn.is_empty()).then(|| std::mem::take(&mut drawn));
                }
                Some(event)
            })();
            told.into_iter().chain(hits)
        })
        .collect()
}

/// A returned permanent cannot get its old bonus ([CR 400.7]: "An object that
/// moves from one zone to another becomes a new object").
///
/// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
fn departure<L: Layout>(
    obs: Observation<'_, L>,
    said: &Said,
    id: u32,
    cause: crate::script::Cause,
) -> Move {
    let source_stats = said.source_stats.and_then(|(source, stats)| {
        let source = source.relayout::<L>();
        obs.shown()
            .is_current(source)
            .then_some((ObjectId(source.slot.num()), stats))
    });
    Move::Departure {
        id,
        cause,
        source_stats,
    }
}

/// CR 702.110b: a creature exploits a creature "when the controller of the
/// exploit ability sacrifices a creature as that ability resolves".
fn exploit_payoff<L: Layout>(t: &GameTable, entry: &StackEntry<L>) -> bool {
    matches!(
        entry
            .ability_in(t)
            .and_then(vellum_card::Ability::trigger)
            .map(|trigger| trigger.event),
        Some(TriggerEvent::Exploits | TriggerEvent::ExploitsMatching(_))
    )
}

/// Keep the face shown at the reveal, before the card can move or a shuffle can
/// reuse its slot. A public look shows it even to the player whose effect revealed it.
fn note_reveal<L: Layout>(t: &GameTable, event: &Event<L>, heard: &mut Heard) {
    if let Event::Reveal {
        slot,
        card,
        face,
        public_look,
        ..
    } = *event
    {
        if public_look {
            heard.public_looks.push(heard.causes.len());
        }
        let def = t.def(card);
        heard.revealed.push((
            ObjectId(slot.num()),
            def.face_name(face).to_owned(),
            def.other_face_name(face).map(str::to_owned),
        ));
    }
}

/// What the engine said of `events` beyond what [`game_events`] tells the viewer of `obs`
///, for their screen to build its script from: what each of the view's events came
/// from, as `said` has it of each of `events`, and the abilities that arrived on the stack
/// and left it between them. `stack` names the entries of the view's stack
/// ([`Heard::stack`]).
pub fn heard<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    events: &[Event<L>],
    said: &[Said],
    stack: Vec<Subject>,
) -> Heard {
    let mut heard = Heard {
        stack,
        ..Heard::default()
    };
    // The engine's group of each event, numbered as [`vellum_engine::event::Tag::groups`]
    // does, and that of the latest event the view tells.
    let mut group = 0_u32;
    let mut told = None;
    for (i, (event, said)) in events.iter().zip(said).enumerate() {
        if i > 0 && !said.together {
            group += 1;
        }
        let cause = said.cause.of(|player| side(obs, player));
        let before = heard.causes.len();
        match (event, said.moved) {
            (Event::StackArrival { entry }, Some(Subject::Ability { id })) => {
                let item = stack_item_read(t, obs, entry, said.words);
                heard.moves.push((
                    before,
                    Move::Arrival {
                        id,
                        item,
                        cause,
                        after_sacrifice: exploit_payoff(t, entry),
                    },
                ));
            }
            (Event::StackDeparture { .. }, Some(Subject::Ability { id })) => {
                heard.moves.push((before, departure(obs, said, id, cause)));
            }
            (Event::StackArrival { entry }, Some(Subject::Object { .. }))
                if entry
                    .spell()
                    .is_some_and(|spell| matches!(spell.slot.place(), SlotPlace::Pool(_))) =>
            {
                heard.copies.push((before, copied(t, obs, entry)));
            }
            (Event::StackArrival { entry }, Some(Subject::Object { slot }))
                if entry.face().is_face_down() =>
            {
                let controller = side(obs, entry.controller());
                let spell = super::build::face_down_spell(slot, controller, entry.face());
                heard.face_down_spells.push((before, spell));
            }
            // A view's draw says its cards, and a spell arrives and leaves as its card moves.
            (
                Event::DrawCard { .. }
                | Event::StackArrival { .. }
                | Event::StackDeparture { .. }
                | Event::ManaTapPayment { .. }
                | Event::TurnPlanChanged(_)
                | Event::GameRestarted,
                _,
            ) => {}
            (Event::LookedAt(look), _) if !look.visible_to(obs.viewer()) => {}
            _ => {
                note_reveal(t, event, &mut heard);
                if let Event::Cast { costs, .. } = *event
                    && let Some((card, face, picks)) = said.modes
                {
                    let def = t.def(card);
                    if let Some(modal) = def
                        .face(face)
                        .spell_ability_with(costs)
                        .and_then(vellum_card::Ability::modes)
                    {
                        let text = vellum_card_text::render_chosen_modes(
                            def,
                            face,
                            modal,
                            picks,
                            &said.words,
                        );
                        heard.modes.push((before, text));
                    }
                }
                if let Event::StepBegins { turn, .. } = *event {
                    heard.step_turns.push((before, turn));
                }
                heard.causes.push(cause);
                heard.together.push(told == Some(group));
                told = Some(group);
                // The commander damage the view tells after this damage is more of its events,
                // of the same group.
                for _ in commander_hits(t, obs, event) {
                    heard.causes.push(cause);
                    heard.together.push(true);
                }
            }
        }
    }
    heard
}

/// The copy of a spell that `entry` puts on the stack, as every player sees it there: a copy
/// in a slot of the shared pool, owned and controlled by the player who put it on the stack,
/// with the name of the card it copies
/// ([CR 707.10](https://yawgatog.com/resources/magic-rules/#R70710)): "A copy of a spell is
/// owned by the player under whose control it was put on the stack."
fn copied<L: Layout>(t: &GameTable, obs: Observation<'_, L>, entry: &StackEntry<L>) -> Copied {
    let item = stack_item(t, obs, entry);
    let StackItem::Spell { slot, .. } = item else {
        unreachable!("a copy of a spell is a spell");
    };
    let player = side(obs, entry.controller());
    let def = t.def(entry.card());
    Copied {
        record: ObjectView::from(ObjectRecord {
            name: Some(def.face_name(entry.face()).to_owned()),
            other_face: def.other_face_name(entry.face()).map(str::to_owned),
            token: true,
            ..ObjectView::hidden(slot, ZoneName::Stack, player, player).into_record()
        }),
        item,
    }
}

/// An engine event as the viewer of `obs` is told it. Public events name objects by slot
/// and take card identities from `obs`. A private look gives its authorized viewer the
/// identity captured before any later movement or shuffle.
fn game_event<L: Layout>(t: &GameTable, obs: Observation<'_, L>, e: &Event<L>) -> GameEvent {
    let side = |p| side(obs, p);
    if let Event::LookedAt(look) = e {
        assert!(
            look.visible_to(obs.viewer()),
            "a private face is projected only to its viewers"
        );
        let def = t.def(look.card);
        return GameEvent::LookedAt {
            card: SeenCard {
                slot: ObjectId(look.slot.num()),
                name: def.face_name(look.face).to_owned(),
                other_face: def.other_face_name(look.face).map(str::to_owned),
            },
            first: look.first,
        };
    }
    match *e {
        Event::LookedAt(_) => unreachable!(),
        Event::ZoneChange {
            object,
            from,
            to,
            reason,
            library_top,
            multiplicity,
        } => GameEvent::ZoneChange {
            slot: ObjectId(object.slot.num()),
            // A card of the command zone that is an Attraction's is opened from its deck. One that
            // leaves the junkyard is known by the table the script plays over (`zone_change`).
            from: if from == vellum_engine::Zone::Command
                && obs.shown().is_attraction_card(object.slot)
            {
                ZoneName::AttractionDeck
            } else {
                from.into()
            },
            to: if to == vellum_engine::Zone::Command && obs.shown().is_attraction_card(object.slot)
            {
                ZoneName::Junkyard
            } else {
                to.into()
            },
            reason: reason.into(),
            library_top,
            count: multiplicity.get(),
        },
        Event::Damage {
            source,
            to,
            amount,
            combat,
            ..
        } => GameEvent::Damage {
            source: ObjectId(source.slot.num()),
            to: recipient(obs, to),
            amount: vellum_engine::UnsignedNumber::to_u64(amount),
            combat,
        },
        Event::Draw { .. }
        | Event::Scry { .. }
        | Event::Surveil { .. }
        | Event::TopOrBottom { .. }
        | Event::LibraryShuffled { .. }
        | Event::LibraryCardPlacedOnTop { .. } => library_event(obs, e),
        Event::DrawCard { .. } => unreachable!("draw slots are grouped with their draw"),
        Event::Reveal { player, slot, .. } => GameEvent::Reveal {
            player: side(player),
            slot: ObjectId(slot.num()),
        },
        Event::ValueChosen { player, value } => GameEvent::ValueChosen {
            player: side(player),
            value: super::build::chosen_name(t, obs, value),
        },
        Event::WordsChosen { player, words } => GameEvent::ValueChosen {
            player: side(player),
            value: words.to_owned(),
        },
        Event::PileChosen { player, first } => GameEvent::ValueChosen {
            player: side(player),
            value: crate::english().format(&crate::prompt::wording::pile_option(u8::from(!first))),
        },
        Event::PrizeClaimed { player } => GameEvent::PrizeClaimed {
            player: side(player),
        },
        Event::DiceAssigned {
            player,
            first,
            other,
        } => GameEvent::ValueChosen {
            player: side(player),
            value: format!("{first} first, {other} second"),
        },
        // A vote is told as any other public choice is, with the option's word.
        Event::Voted { player, option } => GameEvent::ValueChosen {
            player: side(player),
            value: crate::protocol::vote_option(option),
        },
        Event::JoinedPayment {
            player,
            paid,
            total,
        } => GameEvent::JoinedPayment {
            player: side(player),
            paid: vellum_engine::UnsignedNumber::to_u64(paid),
            total: vellum_engine::UnsignedNumber::to_u64(total),
        },
        Event::PermanentAffected {
            object,
            controller,
            source_controller,
            impact,
        } => GameEvent::PermanentAffected {
            slot: ObjectId(object.slot.num()),
            controller: side(controller),
            source_controller: side(source_controller),
            impact: impact.map(|impact| match impact {
                Impact::Helpful => AffectTone::Helpful,
                Impact::Harmful => AffectTone::Harmful,
            }),
        },
        Event::Attached { slot, host } => GameEvent::Attached {
            slot: ObjectId(slot.num()),
            host: ObjectId(host.num()),
        },
        Event::LifeGain { player, amount } => GameEvent::LifeGain {
            player: side(player),
            amount: u64::try_from(vellum_engine::Number::to_i64(amount)).unwrap_or(0),
        },
        Event::LifeLoss { player, amount } => GameEvent::LifeLoss {
            player: side(player),
            amount: vellum_engine::Number::to_i64(amount),
        },
        Event::CountersAdded { .. } | Event::CountersRemoved { .. } => counters_event(e),
        Event::PlayerCounters {
            player,
            kind,
            count,
            ..
        } => GameEvent::PlayerCounters {
            player: side(player),
            name: kind.name().to_owned(),
            count: vellum_engine::UnsignedNumber::to_u64(count),
        },
        Event::Tap { object, .. } => GameEvent::Tap {
            slot: ObjectId(object.slot.num()),
        },
        Event::Untap { object } => GameEvent::Untap {
            slot: ObjectId(object.slot.num()),
        },
        Event::Mana { .. } => mana_event(obs, e),
        Event::ResolutionPayment { player, ref item } => GameEvent::ResolutionPayment {
            player: side(player),
            item: stack_item(t, obs, item),
        },
        Event::ClassLevel { object, level } => GameEvent::ClassLevel {
            slot: ObjectId(object.slot.num()),
            level,
        },
        Event::DoorChanged {
            object,
            door,
            change,
            ..
        } => GameEvent::DoorChanged {
            slot: ObjectId(object.slot.num()),
            door: door.into(),
            unlocked: change != vellum_engine::event::DoorChange::Locked,
        },
        Event::DesignationTaken {
            player,
            designation,
        } => GameEvent::DesignationTaken {
            player: side(player),
            designation: super::build::players::viewed(designation),
        },
        Event::SpeedChanged { player, speed } => GameEvent::SpeedChanged {
            player: side(player),
            speed,
        },
        Event::CombatDamageBatch { .. } => {
            unreachable!("a batch of combat damage is matched by triggers and kept from the sink")
        }
        Event::AbilityFinished => GameEvent::AbilityFinished,
        Event::GameRestarted => unreachable!("a restart is shown by the script's reset"),
        Event::StackArrival { .. } | Event::StackDeparture { .. } => {
            unreachable!("the stack's arrivals and departures are in no view")
        }
        Event::Block { .. } => block_event(obs, e),
        Event::BlocksChanged { blocker, attackers } => GameEvent::BlocksChanged {
            blocker: ObjectId(blocker.slot.num()),
            attackers: slots(crate::protocol::slots_by_id(attackers)),
        },
        Event::Unblocked { attacker } => GameEvent::Unblocked {
            attacker: ObjectId(attacker.slot.num()),
        },
        Event::TokenStackSplit {
            from,
            to,
            multiplicity,
        } => GameEvent::TokenSplit {
            from: ObjectId(from.slot.num()),
            to: ObjectId(to.slot.num()),
            count: multiplicity.get(),
        },
        Event::TokensCreated { controller, tokens } => GameEvent::TokensCreated {
            controller: side(controller),
            tokens: slots(crate::protocol::slots_by_id(tokens)),
            count: obs.shown().each_token(tokens).count(),
        },
        Event::Cast {
            spell, controller, ..
        } => GameEvent::Cast {
            slot: ObjectId(spell.slot.num()),
            controller: side(controller),
            item: cast_item(t, obs, e),
        },
        Event::Ability { .. } => ability_event(t, obs, e, None),
        Event::Attack { player, attackers } => GameEvent::Attack {
            player: side(player),
            attackers: slots(crate::protocol::slots_by_id(attackers)),
        },
        Event::TurnPlanChanged(_) | Event::ManaTapPayment { .. } => {
            unreachable!("the event is kept for engine consumers")
        }
        Event::StepBegins { step, active, .. } => GameEvent::StepBegins {
            step: step.into(),
            active: side(active),
        },
        Event::TurnedFaceUp { object, by: _ } => GameEvent::TurnedFaceUp {
            slot: ObjectId(object.slot.num()),
        },
        Event::GainControl { object, player } => GameEvent::GainControl {
            slot: ObjectId(object.slot.num()),
            player: side(player),
        },
        Event::CoinFlip {
            player,
            won,
            source,
        } => GameEvent::CoinFlip {
            player: side(player),
            won,
            source: ObjectId(source.slot.num()),
        },
        Event::CoinFace {
            player,
            heads,
            source,
            about,
        } => GameEvent::CoinFace {
            player: side(player),
            heads,
            source: ObjectId(source.slot.num()),
            about: about.map(|permanent| ObjectId(permanent.slot.num())),
        },
        Event::DieRolled {
            player,
            sides,
            result,
            natural,
            result_row,
            source,
            ..
        } => GameEvent::DieRolled {
            player: side(player),
            sides,
            result,
            natural: (i64::from(natural) != result).then_some(natural),
            result_row,
            source: source.map(|source| ObjectId(source.slot.num())),
        },
        Event::Lose { player, .. } => GameEvent::Lose {
            player: side(player),
        },
        Event::LeftGame { player, cause } => GameEvent::LeftGame {
            player: side(player),
            cause: super::outcome::loss_reason(&cause),
        },
        Event::Win { player } => GameEvent::Win {
            player: side(player),
        },
        Event::Targeted { .. }
        | Event::Mutated { .. }
        | Event::BecomesMonstrous { .. }
        | Event::BecomesPlotted { .. }
        | Event::Blocked { .. }
        | Event::Cycled { .. }
        | Event::Crime { .. }
        | Event::RingTempted { .. }
        | Event::SpellCopied { .. }
        | Event::Transformed { .. } => {
            unreachable!("only trigger matching reads this event")
        }
    }
}
