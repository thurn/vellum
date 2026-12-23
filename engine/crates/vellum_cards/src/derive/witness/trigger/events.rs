//! Gated openings that distinguish trigger subjects, neighbouring events, repetition,
//! single-batch vs separate events, and turn-tally trigger conditions.

use vellum_card::words::Words;
use vellum_card::{
    Ability, AbilityKind, Amount, Behavior, CardDef, Condition, CounterKind, Dealing, DealtTo,
    Effect, Face, Filter, Seat, Span, Subject, Subtype, Tally, TargetKind, TriggerEvent, TurnStep,
    Types,
};
use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::{Action, P0, P1, Pick};
use vellum_scenario_types::ME;

use crate::derive::play::Stimulus;
use crate::derive::position::apart::more_to_copy;
use crate::derive::position::{LAST_TURN, Place, TURN, with_filter_partners};
use crate::derive::recipe::{self, Opening, cast_partner, players, source_name};
use crate::{CARDS, names, props};

pub(super) fn subject_and_event_openings(def: &'static CardDef) -> Vec<Opening> {
    let mut out = Vec::new();
    for place in Place::of(def) {
        let Place::Battlefield(ix) = place else {
            if place == Place::Hand {
                hand_trigger_openings(def, &mut out);
            }
            continue;
        };
        let face = def.face(ix);
        let source = source_name(def, place);
        enters_this_contrast(def, place, face, &mut out);
        becomes_target_this_contrast(def, place, face, &mut out);
        noncombat_damage(def, place, face, source, &mut out);
        equipment_triggers(def, place, face, source, &mut out);
        dies_vs_leaves(def, place, face, &mut out);
        combat_damage_graveyard(def, place, face, &mut out);
        repeated_casts(def, place, face, false, &mut out);
        repeated_steps(def, place, face, &mut out);
        counters_put(def, place, face, source, &mut out);
        batched_discards(def, place, face, &mut out);
        super::super::combat::attacker_counts(def, place, face, &mut out);
        tally_conditions_battlefield(def, place, face, &mut out);
    }
    out
}

pub(super) fn has_subtype(face: &Face, subtype: Subtype) -> bool {
    face.subtypes.read(&Words::NONE).contains(subtype)
}

/// Upgrade an opening with filter partners and any graveyard targets read by `abilities`.
pub(super) fn with_targets(
    def: &'static CardDef,
    place: Place,
    out: &mut Opening,
    abilities: &[Ability],
) {
    if let Some(upgraded) = with_filter_partners(def, place, &out.start) {
        out.start = upgraded;
    }
    for ability in abilities {
        for target in ability.targets() {
            if target.kind == TargetKind::GraveyardCard {
                out.graveyard_target(def, target.filter);
            }
        }
    }
}

/// Add basic lands so `player` can cast `count` copies of `card`.
pub(super) fn add_mana_for(out: &mut Opening, player: Seat, card: &'static str, count: usize) {
    let Some(cost) = CARDS.get(card).map(|c| c.front().cost) else {
        return;
    };
    for _ in 0..usize::from(cost.generic) * count {
        out.permanent(player, names::ISLAND);
    }
    for (land, symbols) in [
        names::PLAINS,
        names::ISLAND,
        names::SWAMP,
        names::MOUNTAIN,
        names::FOREST,
        names::WASTES,
    ]
    .into_iter()
    .zip(cost.symbols)
    {
        for _ in 0..usize::from(symbols) * count {
            out.permanent(player, land);
        }
    }
}

/// A `Subject::This` enters trigger must ignore another permanent entering, even when the
/// board and graveyard hold legal targets for the ability (e.g. an Equipment or Soldier).
fn enters_this_contrast(def: &'static CardDef, place: Place, face: &Face, out: &mut Vec<Opening>) {
    let has_enters_this = face.abilities.iter().any(|a| {
        a.trigger().is_some_and(|t| {
            !t.delayed
                && matches!(t.subject, Subject::This)
                && matches!(
                    t.event,
                    TriggerEvent::Enters
                        | TriggerEvent::EntersUntapped
                        | TriggerEvent::EntersOrTransformsInto
                )
        })
    });
    if !has_enters_this {
        return;
    }
    let land = if def.name == names::ISLAND {
        names::PLAINS
    } else {
        names::ISLAND
    };
    let mut opening = Opening::new(def, place, "play another permanent beside enters trigger");
    with_targets(def, place, &mut opening, face.abilities);
    opening.hand(P0, land);
    opening.stimuli.extend([
        Stimulus::Try(Action::PlayLand {
            player: P0,
            card: land,
        }),
        Stimulus::Keep,
    ]);
    out.push(opening);
}

/// A `Subject::This` `BecomesTarget*` trigger (such as ward) must ignore an opponent's spell
/// targeting another permanent you control.
fn becomes_target_this_contrast(
    def: &'static CardDef,
    place: Place,
    face: &Face,
    out: &mut Vec<Opening>,
) {
    let has_target_this = face.abilities.iter().any(|a| {
        a.trigger().is_some_and(|t| {
            !t.delayed
                && matches!(t.subject, Subject::This)
                && matches!(
                    t.event,
                    TriggerEvent::BecomesTarget
                        | TriggerEvent::BecomesTargetOfSpell
                        | TriggerEvent::BecomesTargetOfSpellOrAbility
                )
        })
    });
    if !has_target_this || def.name == names::LIGHTNING_BOLT {
        return;
    }
    let mut opening = Opening::new(
        def,
        place,
        "opponent targets another permanent beside target trigger",
    );
    opening.permanent(P0, props::GREEN_CREATURE.card);
    opening.permanent(P1, names::MOUNTAIN);
    opening.own_turn(P1);
    opening.cast(def, P1, names::LIGHTNING_BOLT);
    opening.aim(P1, props::GREEN_CREATURE.card);
    opening.stimuli.push(Stimulus::Keep);
    out.push(opening);
}

/// Noncombat damage via Psionic Gift distinguishes `Dealing::Any` / `Dealing::Noncombat` from
/// `Dealing::Combat` (and `Dealing::Combat` to anything from `Dealing::Any`).
fn noncombat_damage(
    def: &'static CardDef,
    place: Place,
    face: &Face,
    source: &'static str,
    out: &mut Vec<Opening>,
) {
    if def.name == names::PSIONIC_GIFT {
        return;
    }
    let trigger = face.abilities.iter().find_map(|a| {
        let t = a.trigger()?;
        if t.delayed {
            return None;
        }
        match t.event {
            TriggerEvent::DealsDamage {
                dealing: Dealing::Any | Dealing::Noncombat,
                to,
                ..
            } => Some((t, to)),
            TriggerEvent::DealsDamage {
                dealing: Dealing::Combat,
                to: DealtTo::Anything,
                ..
            } => Some((t, DealtTo::Anything)),
            _ => None,
        }
    });
    let Some((trigger, to)) = trigger else {
        return;
    };
    let equip_ix = if matches!(trigger.subject, Subject::AttachedTo)
        && has_subtype(face, Subtype::Equipment)
    {
        equip_ability(face)
    } else {
        None
    };
    let mut opening = Opening::new(def, place, "deal noncombat damage with Psionic Gift");
    with_targets(def, place, &mut opening, face.abilities);
    let creature =
        if matches!(trigger.subject, Subject::This) && face.types.contains(Types::CREATURE) {
            source
        } else if let Some(ix) = equip_ix {
            // Pick a creature name not already on either side of the board so Equip,
            // Psionic Gift and the granted activation all hit the same permanent in
            // every slot order.
            let card = [
                props::GREEN_CREATURE.card,
                props::VANILLA.card,
                props::COLORLESS_CREATURE.card,
                props::GREEN_WHITE_CREATURE.card,
            ]
            .into_iter()
            .find(|&name| {
                name != def.name
                    && !opening
                        .start
                        .setup
                        .players
                        .iter()
                        .any(|p| p.permanents.iter().any(|perm| perm.card == name))
            })
            .unwrap_or(props::GREEN_CREATURE.card);
            opening.permanent(P0, card);
            opening
                .stimuli
                .push(Stimulus::Try(Action::activate(P0, source, ix)));
            opening.aim(P0, card);
            card
        } else {
            return;
        };
    opening.permanent(P0, names::ISLAND);
    opening.permanent(P0, names::ISLAND);
    opening.cast(def, P0, names::PSIONIC_GIFT);
    opening.aim(P0, creature);
    opening
        .stimuli
        .push(Stimulus::Try(Action::activate_granted(P0, creature, 0)));
    match to {
        DealtTo::Permanent(_) => opening.aim(P0, props::FLIER.card),
        _ => opening.stimuli.push(Stimulus::Aim(Action::answer(
            P0,
            DecisionKind::Target,
            Pick::Player { player: P1 },
        ))),
    }
    opening.stimuli.push(Stimulus::Keep);
    out.push(opening);
}

pub(super) fn equip_ability(face: &Face) -> Option<u8> {
    face.abilities
        .iter()
        .position(|a| {
            a.kind() == AbilityKind::Activated
                && matches!(a.body(), Behavior::Data(Effect::Attach { .. }))
        })
        .and_then(|i| u8::try_from(i).ok())
}

/// Equip an Equipment onto a creature before triggering its `AttachedTo` combat or
/// dies/leaves ability.
fn equipment_triggers(
    def: &'static CardDef,
    place: Place,
    face: &Face,
    source: &'static str,
    out: &mut Vec<Opening>,
) {
    if !has_subtype(face, Subtype::Equipment) {
        return;
    }
    let Some(equip_ix) = equip_ability(face) else {
        return;
    };
    let attached = |pred: fn(&TriggerEvent) -> bool| {
        face.abilities.iter().any(|a| {
            a.trigger().is_some_and(|t| {
                !t.delayed && matches!(t.subject, Subject::AttachedTo) && pred(&t.event)
            })
        })
    };
    let trigger_has_targets = face
        .abilities
        .iter()
        .any(|a| a.trigger().is_some() && !a.targets().is_empty());
    if attached(|e| {
        matches!(
            e,
            TriggerEvent::Attacks
                | TriggerEvent::DealsDamage { .. }
                | TriggerEvent::CombatDamageBatch
        )
    }) {
        let mut opening = Opening::new(def, place, "equip a creature and attack");
        if trigger_has_targets {
            with_targets(def, place, &mut opening, face.abilities);
        }
        opening.permanent(P0, props::GREEN_CREATURE.card);
        opening
            .stimuli
            .push(Stimulus::Try(Action::activate(P0, source, equip_ix)));
        opening.aim(P0, props::GREEN_CREATURE.card);
        opening.stimuli.extend([
            Stimulus::PassUntil(TURN, TurnStep::EndOfCombat),
            Stimulus::Keep,
        ]);
        out.push(opening);
    }
    if attached(|e| matches!(e, TriggerEvent::Dies | TriggerEvent::Leaves)) {
        let mut leaves = Opening::new(def, place, "equip a creature and bounce it to library");
        if trigger_has_targets {
            with_targets(def, place, &mut leaves, face.abilities);
        }
        leaves.permanent(P0, props::GREEN_CREATURE.card);
        leaves
            .stimuli
            .push(Stimulus::Try(Action::activate(P0, source, equip_ix)));
        leaves.aim(P0, props::GREEN_CREATURE.card);
        leaves.cast(def, P0, props::SORCERY.card);
        leaves.aim(P0, props::GREEN_CREATURE.card);
        leaves.stimuli.push(Stimulus::Keep);
        out.push(leaves);

        let mut dies = Opening::new(def, place, "equip a creature and destroy it");
        if trigger_has_targets {
            with_targets(def, place, &mut dies, face.abilities);
        }
        dies.permanent(P0, props::GREEN_CREATURE.card);
        dies.stimuli
            .push(Stimulus::Try(Action::activate(P0, source, equip_ix)));
        dies.aim(P0, props::GREEN_CREATURE.card);
        dies.cast(def, P0, names::GET_LOST);
        dies.aim(P0, props::GREEN_CREATURE.card);
        dies.stimuli.push(Stimulus::Keep);
        out.push(dies);
    }
}

/// Remove a creature without destroying it (Oust) to separate `Dies` from `Leaves` for
/// non-`This` triggers.
fn dies_vs_leaves(def: &'static CardDef, place: Place, face: &Face, out: &mut Vec<Opening>) {
    let mut seats = [false; 2];
    for ability in face.abilities {
        let Some(t) = ability.trigger() else {
            continue;
        };
        if t.delayed || !matches!(t.event, TriggerEvent::Dies | TriggerEvent::Leaves) {
            continue;
        }
        if matches!(
            t.subject,
            Subject::This | Subject::AttachedTo | Subject::Carried(_)
        ) {
            continue;
        }
        for &seat in players(t.whose) {
            seats[seat.index()] = true;
        }
    }
    for (idx, needed) in seats.into_iter().enumerate() {
        if !needed {
            continue;
        }
        let target_seat = if idx == 0 { P0 } else { P1 };
        let target_card = if target_seat == P0 {
            props::GREEN_CREATURE.card
        } else {
            props::FLIER.card
        };
        let label = if target_seat == P0 {
            "put your creature into its library"
        } else {
            "put opponent's creature into its library"
        };
        let mut opening = Opening::new(def, place, label);
        with_targets(def, place, &mut opening, face.abilities);
        if target_seat == P0 {
            opening.permanent(P0, props::GREEN_CREATURE.card);
        }
        opening.cast(def, P0, props::SORCERY.card);
        opening.aim(P0, target_card);
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
    }
}

/// Combat damage triggers that target a graveyard card need a matching card in the graveyard
/// and a second attacker to separate `Subject::This` from `Subject::A(Any)`.
fn combat_damage_graveyard(
    def: &'static CardDef,
    place: Place,
    face: &Face,
    out: &mut Vec<Opening>,
) {
    let has_gy = face.abilities.iter().any(|a| {
        a.trigger().is_some_and(|t| {
            !t.delayed
                && matches!(
                    t.event,
                    TriggerEvent::DealsDamage { .. } | TriggerEvent::CombatDamageBatch
                )
        }) && a
            .targets()
            .iter()
            .any(|spec| spec.kind == TargetKind::GraveyardCard)
    });
    if !has_gy {
        return;
    }
    let mut opening = Opening::new(def, place, "attack with a graveyard target");
    with_targets(def, place, &mut opening, face.abilities);
    opening.permanent(P0, props::GREEN_CREATURE.card);
    opening.stimuli.extend([
        Stimulus::PassUntil(TURN, TurnStep::EndOfCombat),
        Stimulus::Keep,
    ]);
    out.push(opening);
}

/// A second cast in the same turn tests the turn limit. A cast on the
/// player's next turn distinguishes that limit from a one-shot trigger.
pub(super) fn repeated_casts(
    def: &'static CardDef,
    place: Place,
    face: &Face,
    across_turns: bool,
    out: &mut Vec<Opening>,
) {
    let mut seen_cards = Vec::new();
    for ability in face.abilities {
        let Some(t) = ability.trigger() else {
            continue;
        };
        if t.delayed
            || (across_turns && !ability.is_once_each_turn())
            || t.cast_number.is_some()
            || !matches!(
                t.event,
                TriggerEvent::Casts | TriggerEvent::CastsFrom(Zone::Hand)
            )
            || matches!(t.subject, Subject::This | Subject::Carried(_))
        {
            continue;
        }
        let filter = match t.subject {
            Subject::A(f) | Subject::Another(f) | Subject::ThisOr(f) => f,
            _ => Filter::Any,
        };
        for &player in players(t.whose) {
            let partner = cast_partner(def, player, filter, Zone::Stack).filter(|name| {
                CARDS.get(name).is_some_and(|c| {
                    let f = c.front();
                    !has_subtype(f, Subtype::Aura)
                        && f.abilities
                            .iter()
                            .all(|a| a.kind() != AbilityKind::Spell || a.targets().is_empty())
                })
            });
            // The first matching spell may need a target that the first cast
            // removes. Try an untargeted artifact in the appended games.
            let Some(card) = partner.or_else(|| {
                let card = CARDS.get(props::EQUIPMENT.card)?;
                (across_turns
                    && card.name != def.name
                    && recipe::matches(filter, card, player, Zone::Stack))
                .then_some(card.name)
            }) else {
                continue;
            };
            if seen_cards.contains(&(player, card)) {
                continue;
            }
            seen_cards.push((player, card));
            let label = if across_turns {
                "cast matching spells on successive turns"
            } else {
                "cast two matching spells"
            };
            let mut opening = Opening::new(def, place, label);
            with_targets(def, place, &mut opening, face.abilities);
            opening.permanent(P0, props::GREEN_CREATURE.card);
            opening.own_turn(player);
            let setup = &mut opening.start.setup.players[player.index()];
            let copies = [card; 3];
            let count = if across_turns { 3 } else { 2 };
            setup.hand = Vec::leak([setup.hand, &copies[..count]].concat());
            opening.admit(def, card);
            add_mana_for(&mut opening, player, card, 2);
            let cast = Stimulus::Try(Action::cast(player, card));
            opening.stimuli.extend([cast, cast]);
            if across_turns {
                let turn = if player == P0 { TURN } else { LAST_TURN };
                opening
                    .stimuli
                    .extend([Stimulus::PassUntil(turn + 2, TurnStep::PrecombatMain), cast]);
            }
            out.push(opening);
        }
    }
}

/// Wait through two occurrences of a step trigger (with filter partners and graveyard targets)
/// so `next time` (`delayed`) and adjacent step mutations are distinguished.
fn repeated_steps(def: &'static CardDef, place: Place, face: &Face, out: &mut Vec<Opening>) {
    let mut seen = Vec::new();
    for ability in face.abilities {
        let Some(t) = ability.trigger() else {
            continue;
        };
        if t.delayed {
            continue;
        }
        let TriggerEvent::Step(step) = t.event else {
            continue;
        };
        for &player in players(t.whose) {
            if seen.contains(&(player, step)) {
                continue;
            }
            seen.push((player, step));
            let turn = if player == P0 {
                TURN + 2
            } else {
                LAST_TURN + 2
            };
            let mut opening = Opening::new(def, place, "wait for a step twice");
            with_targets(def, place, &mut opening, face.abilities);
            for &card in more_to_copy(ability) {
                opening.permanent(P0, card);
                opening.admit(def, card);
            }
            opening
                .stimuli
                .extend([Stimulus::PassUntil(turn, step), Stimulus::Keep]);
            out.push(opening);
        }
    }
}

/// Exercise `CountersPut` triggers with a single batch of two +1/+1 counters (Elven Rite),
/// a different counter kind (Scar) when restricted to +1/+1, and two separate placements
/// (Battlegrowth).
fn counters_put(
    def: &'static CardDef,
    place: Place,
    face: &Face,
    source: &'static str,
    out: &mut Vec<Opening>,
) {
    let trigger = face.abilities.iter().find_map(|a| {
        let t = a.trigger()?;
        if t.delayed {
            return None;
        }
        match t.event {
            TriggerEvent::CountersPut(kind) => Some((t, kind)),
            _ => None,
        }
    });
    let Some((t, kind)) = trigger else {
        return;
    };
    let recipient = match t.subject {
        Subject::This if face.types.contains(Types::CREATURE) => source,
        Subject::A(_) | Subject::Another(_) | Subject::ThisOr(_) => props::GREEN_CREATURE.card,
        _ => return,
    };
    let ally = if recipient == props::GREEN_CREATURE.card {
        props::GREEN_CREATURE.card
    } else {
        props::VANILLA.card
    };
    if t.batched && def.name != names::ELVEN_RITE {
        let mut batch = Opening::new(def, place, "put two +1/+1 counters in one batch");
        batch.permanent(P0, ally);
        batch.permanent(P0, names::FOREST);
        batch.permanent(P0, names::FOREST);
        batch.cast(def, P0, names::ELVEN_RITE);
        batch.aim(P0, recipient);
        batch.stimuli.push(Stimulus::Keep);
        out.push(batch);
    }
    if matches!(kind, Some(CounterKind::PlusOne | CounterKind::MinusOne)) && def.name != names::SCAR
    {
        let mut wrong = Opening::new(def, place, "put a -1/-1 counter instead");
        wrong.permanent(P0, ally);
        wrong.permanent(P0, names::SWAMP);
        wrong.cast(def, P0, names::SCAR);
        wrong.aim(P0, recipient);
        wrong.stimuli.push(Stimulus::Keep);
        out.push(wrong);
    }
    if def.name != names::BATTLEGROWTH {
        let mut twice = Opening::new(def, place, "put +1/+1 counters twice separately");
        twice.permanent(P0, ally);
        twice.permanent(P0, names::FOREST);
        twice.permanent(P0, names::FOREST);
        let setup = &mut twice.start.setup.players[P0.index()];
        setup.hand = Vec::leak([setup.hand, &[names::BATTLEGROWTH, names::BATTLEGROWTH]].concat());
        twice.admit(def, names::BATTLEGROWTH);
        twice.stimuli.extend([
            Stimulus::Try(Action::cast(P0, names::BATTLEGROWTH)),
            Stimulus::Aim(ME.targets(recipient)),
            Stimulus::Try(Action::cast(P0, names::BATTLEGROWTH)),
            Stimulus::Aim(ME.targets(recipient)),
            Stimulus::Keep,
        ]);
        out.push(twice);
    }
}

/// Discard two cards in a single batch (Thirst for Discovery with non-basic-land cards in hand)
/// to separate `batched: true` from `batched: false` on discard triggers.
fn batched_discards(def: &'static CardDef, place: Place, face: &Face, out: &mut Vec<Opening>) {
    let has_batched_discard = face.abilities.iter().any(|a| {
        a.trigger()
            .is_some_and(|t| !t.delayed && t.batched && t.event == TriggerEvent::Discards)
    });
    if !has_batched_discard || def.name == names::THIRST_FOR_DISCOVERY {
        return;
    }
    let mut opening = Opening::new(def, place, "discard two cards in one batch");
    opening.start.setup.players[P0.index()].hand = &[
        props::VANILLA.card,
        props::FLIER.card,
        names::THIRST_FOR_DISCOVERY,
    ];
    opening.admit(def, names::THIRST_FOR_DISCOVERY);
    opening
        .stimuli
        .push(Stimulus::Try(Action::cast(P0, names::THIRST_FOR_DISCOVERY)));
    opening.stimuli.push(Stimulus::Keep);
    out.push(opening);
}

fn has_tally(abilities: &[Ability], want: Tally, only_enters: bool) -> bool {
    abilities.iter().any(|ability| {
        let Some(t) = ability.trigger() else {
            return false;
        };
        if t.delayed || (only_enters && t.event != TriggerEvent::Enters) {
            return false;
        }
        ability.condition().is_some_and(|cond| {
            cond.any(&|c| {
                matches!(
                    *c,
                    Condition::Compare(Amount::Tally(_, tally, Span::ThisTurn), _, _)
                        if tally == want
                )
            })
        })
    })
}

/// Meet turn-tally trigger conditions (life gained >= 4, creature died, descended) before an
/// end-step trigger checks them.
fn tally_conditions_battlefield(
    def: &'static CardDef,
    place: Place,
    face: &Face,
    out: &mut Vec<Opening>,
) {
    if has_tally(face.abilities, Tally::LifeGained, false) {
        let mut opening = Opening::new(def, place, "gain 6 life before end step");
        opening.permanent(P0, props::GREEN_CREATURE.card);
        opening.permanent(P0, props::GREEN_WHITE_CREATURE.card);
        let setup = &mut opening.start.setup.players[P0.index()];
        setup.hand = Vec::leak([setup.hand, &[props::SORCERY.card, props::SORCERY.card]].concat());
        opening.stimuli.extend([
            Stimulus::Try(Action::cast(P0, props::SORCERY.card)),
            Stimulus::Aim(ME.targets(props::GREEN_CREATURE.card)),
            Stimulus::Try(Action::cast(P0, props::SORCERY.card)),
            Stimulus::Aim(ME.targets(props::GREEN_WHITE_CREATURE.card)),
            Stimulus::PassUntil(TURN, TurnStep::End),
            Stimulus::Keep,
        ]);
        out.push(opening);
    }
    if has_tally(face.abilities, Tally::CreaturesDied, false) {
        let mut opening = Opening::new(def, place, "destroy a creature before end step");
        opening.cast(def, P0, names::GET_LOST);
        opening.aim(P0, props::FLIER.card);
        opening
            .stimuli
            .extend([Stimulus::PassUntil(TURN, TurnStep::End), Stimulus::Keep]);
        out.push(opening);
    }
    if has_tally(face.abilities, Tally::Descended, false) && def.name != names::MENTAL_NOTE {
        let mut opening = Opening::new(def, place, "mill permanent cards before end step");
        opening.start = opening.start.library(
            P0,
            &[
                props::VANILLA.card,
                props::FLIER.card,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        );
        opening.cast(def, P0, names::MENTAL_NOTE);
        opening
            .stimuli
            .extend([Stimulus::PassUntil(TURN, TurnStep::End), Stimulus::Keep]);
        out.push(opening);
    }
}

/// Hand openings for Auras with noncombat damage triggers and enters triggers with turn-tally
/// conditions (creature died this turn, opponent lost life this turn).
fn hand_trigger_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    let face = def.front();
    let aura_damage = has_subtype(face, Subtype::Aura)
        && def.name != names::PSIONIC_GIFT
        && face.abilities.iter().any(|a| {
            a.trigger().is_some_and(|t| {
                !t.delayed
                    && matches!(t.subject, Subject::AttachedTo)
                    && matches!(
                        t.event,
                        TriggerEvent::DealsDamage {
                            dealing: Dealing::Any | Dealing::Noncombat,
                            ..
                        }
                    )
            })
        });
    if aura_damage {
        let mut opening = Opening::new(def, Place::Hand, "enchant and deal noncombat damage");
        opening.permanent(P0, props::GREEN_CREATURE.card);
        opening.permanent(P0, names::ISLAND);
        opening.permanent(P0, names::ISLAND);
        opening.cast(def, P0, def.name);
        opening.aim(P0, props::GREEN_CREATURE.card);
        opening.cast(def, P0, names::PSIONIC_GIFT);
        opening.aim(P0, props::GREEN_CREATURE.card);
        opening.stimuli.extend([
            Stimulus::Try(Action::activate_granted(P0, props::GREEN_CREATURE.card, 0)),
            Stimulus::Aim(Action::answer(
                P0,
                DecisionKind::Target,
                Pick::Player { player: P1 },
            )),
            Stimulus::Keep,
        ]);
        out.push(opening);
    }
    if has_tally(face.abilities, Tally::CreaturesDied, true) {
        let mut opening = Opening::new(def, Place::Hand, "destroy a creature then cast");
        opening.cast(def, P0, names::GET_LOST);
        opening.aim(P0, props::FLIER.card);
        opening.cast(def, P0, def.name);
        out.push(opening);
    }
    if has_tally(face.abilities, Tally::LifeLost, true) {
        let mut opening = Opening::new(def, Place::Hand, "damage opponent then cast");
        opening.cast(def, P0, names::LIGHTNING_BOLT);
        opening.stimuli.push(Stimulus::Aim(Action::answer(
            P0,
            DecisionKind::Target,
            Pick::Player { player: P1 },
        )));
        opening.cast(def, P0, def.name);
        out.push(opening);
    }
}

/// Add a cycling ability whose only costs are two mana and the card itself.
/// Each activation both discards the card and draws a fresh one.
pub(super) fn cycle_cards(def: &CardDef, opening: &mut Opening, player: Seat, count: u8) {
    let card = names::KEENEYE_AVEN;
    let setup = &mut opening.start.setup.players[player.index()];
    let mut hand = setup.hand.to_vec();
    hand.extend(std::iter::repeat_n(card, usize::from(count)));
    setup.hand = Vec::leak(hand);
    opening.admit(def, card);
    for _ in 0..count {
        opening.permanent(player, names::ISLAND);
        opening.permanent(player, names::ISLAND);
        opening
            .stimuli
            .push(Stimulus::Try(Action::activate(player, card, 0)));
    }
}
