//! Play the source with another legal recipient, or use what it granted after it resolves.

use vellum_card::{
    Ability, AbilityKind, Amount, CardDef, Condition, CounterKind, Draws, Duration, Effect, FaceIx,
    Filter, Measure, Node, Objects, Players, Span, Subject, Subtype, Tally, TriggerEvent, Types,
    Words,
};
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent};

use super::has_effect;
use crate::derive::play::{Stimulus, direct_action, with_extra_stops};
use crate::derive::position::{Place, TURN, partners};
use crate::derive::recipe::{Opening, cast_partner};
use crate::derive::witness::{followed, own};
use crate::{CARDS, names, props};

pub(in crate::derive) fn recipient_openings(def: &'static CardDef) -> Vec<Opening> {
    let mut out = Vec::new();
    aura_activations(def, &mut out);
    combat_groups(def, &mut out);
    own::hand_choices(def, &mut out);
    play_exiled(def, &mut out);
    out
}

/// Cast an Aura before trying its own activated abilities and the ones it gives the
/// enchanted creature. An Aura put on the battlefield unattached goes to the graveyard
/// before anyone can activate it. The opponent has other creatures to target.
fn aura_activations(def: &'static CardDef, out: &mut Vec<Opening>) {
    let face = def.front();
    if !face.subtypes.read(&Words::NONE).contains(Subtype::Aura) {
        return;
    }
    let wearer = props::GREEN_CREATURE.card;
    for (granted, abilities) in [(false, face.abilities), (true, face.grants)] {
        for (i, ability) in abilities.iter().enumerate() {
            if ability.kind() != AbilityKind::Activated
                || !ability.zones().contains(Zone::Battlefield)
            {
                continue;
            }
            let index = u8::try_from(i).expect("a face has fewer than 256 abilities");
            let (who, action) = if granted {
                (
                    "enchanted creature",
                    Action::activate_granted(P0, wearer, index),
                )
            } else {
                ("Aura", Action::activate(P0, def.name, index))
            };
            let mut opening = Opening::new(
                def,
                Place::Hand,
                format!("activate {who} ability {i} after enchanting a creature"),
            );
            opening.permanent(P0, wearer);
            opening.cast(def, P0, def.name);
            opening.aim(P0, wearer);
            opening.stimuli.push(Stimulus::Try(action));
            out.push(opening);
        }
    }
}

/// With no combatants a spell that affects attackers can resolve without changing
/// anything. Keep an attacker distinct from the source, even for a creature type
/// that the ordinary combat openings lack. Check the effect before combat damage.
fn combat_groups(def: &'static CardDef, out: &mut Vec<Opening>) {
    for (i, ability) in def.front().abilities.iter().enumerate() {
        let Some((place, action)) = direct_action(def, i) else {
            continue;
        };
        let mut combat = false;
        let mut subtype = None;
        let mut inspect = |filter: &Filter| {
            filter.walk(&mut |part| match part {
                Node::Filter(
                    Filter::Attacking
                    | Filter::Blocking
                    | Filter::Blocked
                    | Filter::InCombatWith(..)
                    | Filter::AttackingSameAs(_),
                ) => {
                    combat = true;
                }
                Node::Filter(f @ Filter::SubtypeWord(_)) => subtype = Some(*f),
                _ => {}
            });
        };
        ability.walk(&mut |node| {
            if let Node::Objects(Objects::All {
                zone: Zone::Battlefield,
                filter,
            }) = node
            {
                inspect(filter);
            }
        });
        let group = ability.targets().is_empty();
        for target in ability.targets() {
            inspect(&target.filter);
        }
        if !combat || (!group && subtype.is_none()) {
            continue;
        }
        let mut opening = Opening::new(def, place, format!("use ability {i} after blocks"));
        let attacker = subtype
            .and_then(|f| partners::candidate(def, f, &|_| false))
            .filter(|(_, permanent)| !permanent.token)
            .map_or(props::GREEN_CREATURE.card, |(_, permanent)| permanent.card);
        opening.admit(def, attacker);
        opening.permanent(P0, attacker);
        opening.stimuli.extend([
            Stimulus::PassUntil(TURN, TurnStep::DeclareBlockers),
            Stimulus::Try(action),
        ]);
        let mut plays = vec![(opening.label, opening.stimuli)];
        with_extra_stops(def, &mut plays);
        out.extend(plays.into_iter().map(|(label, stimuli)| Opening {
            label,
            stimuli,
            start: opening.start,
            place,
        }));
    }
}

/// A permission has no visible effect until someone exercises it. Cast the
/// exiled card in the same turn, after combat for an attack trigger.
fn play_exiled(def: &'static CardDef, out: &mut Vec<Opening>) {
    for ability in def.front().abilities {
        if !has_effect(ability, &|e| {
            matches!(
                e,
                Effect::PermitCast {
                    player: Players::You,
                    cards: Objects::Those,
                    duration: Duration::EndOfTurn | Duration::UntilYourNextEndStep,
                    ..
                } | Effect::PermitCastFreeFor {
                    player: Players::You,
                    cards: Objects::Those,
                    duration: Duration::EndOfTurn | Duration::UntilYourNextEndStep,
                    ..
                }
            )
        }) || !has_effect(ability, &|e| matches!(e, Effect::Exile(_)))
        {
            continue;
        }
        let mut opening = if ability.kind() == AbilityKind::Spell {
            let mut opening =
                Opening::new(def, Place::Hand, "cast a spell and play its exiled card");
            opening.cast(def, P0, def.name);
            opening
        } else if ability.trigger().is_some_and(|t| {
            matches!(
                t.event,
                TriggerEvent::Attacks
                    | TriggerEvent::AttacksWith(_)
                    | TriggerEvent::PlayerAttacks(_)
            )
        }) {
            let mut opening = Opening::new(
                def,
                Place::Battlefield(FaceIx::FRONT),
                "attack and play the exiled card",
            );
            if !def.front().types.contains(vellum_card::Types::CREATURE) {
                opening.permanent(P0, props::GREEN_CREATURE.card);
            }
            opening
                .stimuli
                .push(Stimulus::PassUntil(TURN, TurnStep::PostcombatMain));
            opening
        } else {
            continue;
        };
        // A free spell keeps this test independent of the mana spent on the source.
        let spell = props::COLORLESS_CREATURE.card;
        let setup = &mut opening.start.setup.players[P0.index()];
        setup.library = Vec::leak([&[spell], setup.library].concat());
        opening
            .stimuli
            .push(Stimulus::CastFrom(P0, spell, Zone::Exile));
        out.push(opening);
    }
}

/// Play these last so that a new position never renumbers an exported scenario.
pub(in crate::derive) fn sequence_openings(def: &'static CardDef) -> Vec<Opening> {
    let mut out = Vec::new();
    if def.front().grants.iter().any(|a| {
        a.trigger()
            .is_some_and(|t| t.event == TriggerEvent::Step(TurnStep::End))
    }) && let Some(equip) = super::equip_ability(def.front())
    {
        let mut opening = Opening::new(
            def,
            IN_PLAY,
            "keep the equipped creature untapped until the end step",
        );
        opening.permanent(P0, props::GREEN_CREATURE.card);
        opening.stimuli.extend([
            Stimulus::Try(Action::activate(P0, def.name, equip)),
            Stimulus::PassUntil(TURN, TurnStep::End),
        ]);
        out.push(opening);
    }
    for (i, ability) in def.front().abilities.iter().enumerate() {
        let index = u8::try_from(i).expect("a face has fewer than 256 abilities");
        if let Some(trigger) = ability.trigger() {
            trigger_positions(def, ability, trigger, &mut out);
        }
        if let Some((place, action)) = direct_action(def, i) {
            direct_positions(def, ability, place, action, &mut out);
        }
        if ability.unearth_exile_index().is_some() {
            // The delayed exile hides whether the creature would leave for another zone.
            let mut opening = Opening::new(
                def,
                Place::Graveyard,
                "destroy the returned creature before the end step",
            );
            opening
                .stimuli
                .push(Stimulus::Try(Action::activate(P0, def.name, index)));
            opening.cast(def, P0, names::GET_LOST);
            opening.aim(P0, def.name);
            out.push(opening);
        }
        if let Some(turns) = followed::time_counters(ability) {
            followed::suspend(def, (index, ability), turns, &mut out);
        }
        if ability.is_reconfigure_unattach()
            && let Some(attach) = super::equip_ability(def.front())
        {
            let mut opening = Opening::new(def, IN_PLAY, "pay both reconfigure costs");
            opening.permanent(P0, props::GREEN_CREATURE.card);
            for (land, count) in [
                names::PLAINS,
                names::ISLAND,
                names::SWAMP,
                names::MOUNTAIN,
                names::FOREST,
                names::WASTES,
            ]
            .into_iter()
            .zip(ability.cost().mana.symbols)
            {
                for _ in 0..count {
                    opening.permanent(P0, land);
                }
            }
            opening.stimuli.extend([
                Stimulus::Try(Action::activate(P0, def.name, attach)),
                Stimulus::Try(Action::activate(P0, def.name, index)),
            ]);
            out.push(opening);
        }
        own::stolen_return(def, i, &mut out);
        own::filtered_hand(def, i, &mut out);
    }
    super::sequences::openings(def, &mut out);
    out
}

const IN_PLAY: Place = Place::Battlefield(FaceIx::FRONT);

fn trigger_positions(
    def: &'static CardDef,
    ability: &Ability,
    trigger: &vellum_card::Trigger,
    out: &mut Vec<Opening>,
) {
    let in_play = |label| Opening::new(def, IN_PLAY, label);
    let mut opening;
    match trigger.event {
        TriggerEvent::Draws(Draws::Nth(2 | 3)) => {
            opening = in_play("draw three cards in one turn");
            opening.cast(def, P0, names::THIRST_FOR_DISCOVERY);
        }
        TriggerEvent::CountersPut(Some(CounterKind::MinusOne)) => {
            opening = in_play("put a minus counter on a creature");
            opening.cast(def, P0, names::SCAR);
            opening.aim(P0, props::VANILLA.card);
        }
        TriggerEvent::Casts if ability.is_extort() => {
            // Draining yourself as well cancels out in your life total. A trigger
            // that counts the life gained distinguishes the two payments.
            opening = in_play("count the life gained from extort");
            opening.permanent(P0, names::SANGUINE_BOND);
            opening.admit(def, names::SANGUINE_BOND);
            opening.cast(def, P0, props::VANILLA.card);
        }
        TriggerEvent::Casts
            if has_effect(ability, &|e| {
                matches!(e, Effect::Regenerate(_) | Effect::Untap(Objects::This))
            }) =>
        {
            let Subject::A(filter) = trigger.subject else {
                return;
            };
            let Some(spell) = cast_partner(def, P0, filter, Zone::Hand) else {
                return;
            };
            opening = in_play("cast a matching spell before using the triggered effect");
            if has_effect(ability, &|e| matches!(e, Effect::Untap(_))) {
                tap(&mut opening, P0, def.name);
            }
            opening.cast(def, P0, spell);
            if has_effect(ability, &|e| matches!(e, Effect::Regenerate(_))) {
                opening.permanent(P0, names::PLAINS);
                opening.permanent(P0, names::PLAINS);
                opening.cast(def, P0, names::DAY_OF_JUDGMENT);
            }
        }
        TriggerEvent::Dies
            if matches!(trigger.subject, Subject::This)
                && def.front().types.contains(Types::ENCHANTMENT) =>
        {
            opening = in_play("destroy the enchantment");
            opening.cast(def, P0, names::GET_LOST);
            opening.aim(P0, def.name);
        }
        TriggerEvent::Blocks { .. }
            if has_effect(ability, &|e| {
                matches!(
                    e,
                    Effect::Modify {
                        objects: Objects::This,
                        ..
                    }
                )
            }) =>
        {
            opening = in_play("block a ground attacker");
            // A ground attacker survives the unmodified blocker but can die to its bonus.
            opening.start.setup.players[P1.index()].permanents = &[];
            opening.permanent(P1, props::GREEN_CREATURE.card);
            opening
                .stimuli
                .push(Stimulus::PassUntil(TURN + 1, TurnStep::DeclareBlockers));
        }
        TriggerEvent::Step(TurnStep::Upkeep)
            if has_effect(ability, &|e| {
                matches!(
                    e,
                    Effect::CreateCopies {
                        of: Objects::AttachedTo,
                        ..
                    }
                )
            }) =>
        {
            opening = Opening::new(def, Place::Hand, "copy the enchanted creature at upkeep");
            opening.start = opening.start.at(TURN - 2, P0, TurnStep::PrecombatMain);
            opening.permanent(P0, props::GREEN_CREATURE.card);
            opening.cast(def, P0, def.name);
            opening.aim(P0, props::GREEN_CREATURE.card);
            opening
                .stimuli
                .push(Stimulus::PassUntil(TURN, TurnStep::Upkeep));
        }
        TriggerEvent::Enters if matches!(trigger.subject, Subject::This) => {
            if let Some(play) = super::entering_recipient(def, ability) {
                out.push(play);
            }
            return;
        }
        _ => return followed::combat_sequence(def, ability, trigger.event, out),
    }
    opening.stimuli.push(Stimulus::Keep);
    out.push(opening);
}

/// Pay a cost that needs several distinct permanents. Keep a creature spell on top so
/// the permission to play an exiled card is visible even after paying the cost.
fn multiple_payments(
    def: &'static CardDef,
    ability: &Ability,
    place: Place,
    action: Action,
    n: u8,
    out: &mut Vec<Opening>,
) {
    let permit = has_effect(ability, &|e| {
        matches!(
            e,
            Effect::PermitCast { .. } | Effect::PermitCastFreeFor { .. }
        )
    });
    if !permit && !has_effect(ability, &|e| e.created_token_kinds().next().is_some()) {
        return;
    }
    let mut opening = Opening::new(def, place, "pay with several permanents");
    let Some(filter) = ability.cost().parts().iter().find_map(|part| match part {
        vellum_card::CostPart::Chosen(_, chosen) if chosen.zone == Zone::Battlefield => {
            Some(chosen.filter)
        }
        _ => None,
    }) else {
        return;
    };
    let choices = [
        props::COLORLESS_CREATURE.card,
        props::EQUIPMENT.card,
        props::ARTIFACT.card,
        props::GREEN_CREATURE.card,
        props::VANILLA.card,
        props::FLIER.card,
    ];
    for card in choices
        .into_iter()
        .filter(|&card| {
            CARDS.get(card).is_some_and(|c| {
                partners::matches(filter, P0, &|part| {
                    partners::printed(part, Permanent::new(card), c.front(), Zone::Battlefield)
                }) == Some(true)
            })
        })
        .take(usize::from(n))
    {
        opening.permanent(P0, card);
    }
    opening.stimuli.push(Stimulus::Try(action));
    if permit {
        let spell = props::FLASH_CREATURE.card;
        let mine = &mut opening.start.setup.players[P0.index()];
        mine.library = Vec::leak([&[spell], mine.library].concat());
        opening
            .stimuli
            .push(Stimulus::CastFrom(P0, spell, Zone::Exile));
    }
    out.push(opening);
}

fn tap(opening: &mut Opening, player: vellum_card::Seat, card: &str) {
    let setup = &mut opening.start.setup.players[player.index()];
    let mut board = setup.permanents.to_vec();
    if let Some(permanent) = board.iter_mut().find(|p| p.card == card) {
        permanent.tapped = true;
        setup.permanents = Vec::leak(board);
    }
}

/// Give the source and target different states, and set up the cost or condition
/// before casting a spell or activating an ability.
fn direct_positions(
    def: &'static CardDef,
    ability: &Ability,
    place: Place,
    action: Action,
    out: &mut Vec<Opening>,
) {
    own::creature_counts(def, ability, place, action, out);
    own::graveyard_branch(def, ability, place, action, out);
    if let [target] = ability.targets()
        && matches!(target.filter, Filter::SubtypeWord(_))
        && has_effect(ability, &|e| {
            matches!(
                e,
                Effect::Modify {
                    objects: Objects::Target(_),
                    ..
                }
            )
        })
        && let Some(card) = cast_partner(def, P0, target.filter, Zone::Battlefield)
    {
        let mut opening = Opening::new(def, place, "modify another creature of the requested type");
        opening.permanent(P0, card);
        opening.admit(def, card);
        // Protection matters when it makes the target illegal for a removal spell.
        if has_effect(ability, &|e| {
            e.modifications()
                .iter()
                .any(|m| matches!(m, vellum_card::Modification::AddProtection(_)))
        }) {
            opening.cast(def, P0, names::GET_LOST);
            opening.aim(P0, card);
            opening.stimuli.push(Stimulus::TryRespond(P0, action));
        } else {
            opening.stimuli.push(Stimulus::Try(action));
        }
        opening.aim(P0, card);
        out.push(opening);
    }
    if has_effect(ability, &|e| matches!(e, Effect::Untap(_))) {
        let mut opening = Opening::new(def, place, "untap a tapped permanent");
        tap(&mut opening, P0, def.name);
        tap(&mut opening, P1, props::ARTIFACT.card);
        opening.stimuli.push(Stimulus::Try(action));
        out.push(opening);
    }
    if ability.condition().is_some_and(|c| {
        c.any(&|part| {
            matches!(
                part,
                Condition::Compare(
                    Amount::Count(Objects::InZoneOf {
                        zone: Zone::Hand,
                        ..
                    }),
                    _,
                    Amount::Fixed(0)
                )
            )
        })
    }) && place != Place::Hand
    {
        let mut opening = Opening::new(def, place, "activate with an empty hand");
        opening.start = opening.start.hand(P0, &[]);
        opening.stimuli.push(Stimulus::Try(action));
        out.push(opening);
    }
    if has_effect(ability, &|e| {
        matches!(
            e,
            Effect::If {
                condition: Condition::Compare(
                    Amount::Tally(_, Tally::CreaturesDied, Span::ThisTurn),
                    _,
                    _
                ),
                ..
            }
        )
    }) {
        for player in [P0, P1] {
            let mut opening =
                Opening::new(def, place, format!("after one creature of {player:?} dies"));
            opening.permanent(player, props::GREEN_CREATURE.card);
            opening.start.setup.players[P0.index()].graveyard = &[names::PLAINS];
            opening.cast(def, P0, names::GET_LOST);
            opening.aim(P0, props::GREEN_CREATURE.card);
            opening.stimuli.push(Stimulus::Try(action));
            out.push(opening);
        }
    }
    if ability.kind() == AbilityKind::Activated
        && let Some(Measure::Count(n @ 2..=4)) = ability.cost().measure()
    {
        multiple_payments(def, ability, place, action, n, out);
    }
}
