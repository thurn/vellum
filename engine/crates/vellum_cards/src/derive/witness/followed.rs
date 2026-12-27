//! Positions from which the generator plays some of a card's openings again, after every other
//! opening, each followed by an action of player 0's that shows what the opening changed.

use crate::derive::play::Stimulus;
use crate::derive::position::{Place, TURN};
use crate::derive::recipe::{Opening, lands_for_mana_spent};
use vellum_card::{Ability, FaceIx, ManaCost, TriggerEvent, TurnStep, Zone};
use vellum_engine::card::{AbilityKind, Behavior, CardDef, Effect};
use vellum_scenario::{Action, P0, P1};
use vellum_scenario_types::ME;

use super::Witness;
use super::damage::prevention_followed;
use super::effects::has_effect;
use super::regeneration::{DESTROY_ALL_CREATURES, target_shields};
use crate::{names, props};

/// A position to play some of a card's openings from again, and what player 0 does after each.
pub(in crate::derive) struct Followed {
    pub(in crate::derive) witness: &'static Witness,
    /// The labels of the openings to play from it, or every opening when `None`.
    pub(in crate::derive) only: Option<Vec<String>>,
    /// What player 0 tries once the opening has resolved, if anything.
    pub(in crate::derive) then: Option<Action>,
}

/// The labels of the openings that play an ability of `def` with an instruction `wanted`
/// accepts: "cast" for a spell, "activate ability <i>" for an activated ability.
pub(super) fn openings_with(def: &CardDef, wanted: &impl Fn(&Effect) -> bool) -> Vec<String> {
    let mut out = Vec::new();
    for face in def.faces {
        for (i, ability) in face.abilities.iter().enumerate() {
            let Behavior::Data(effect) = ability.body() else {
                continue;
            };
            if !effect.any(wanted) {
                continue;
            }
            let label = match ability.kind() {
                AbilityKind::Spell => "cast".to_owned(),
                AbilityKind::Activated => format!("activate ability {i}"),
                _ => continue,
            };
            if !out.contains(&label) {
                out.push(label);
            }
        }
    }
    out
}

/// The positions the generator plays `def`'s openings from again after every other: Day of
/// Judgment after each ability that regenerates, a shield on each object a destroy
/// instruction may take that the ordinary witnesses leave unshielded, and damage to every
/// player or creature after each ability that prevents damage to one.
pub(in crate::derive) fn followed(def: &'static CardDef) -> Vec<Followed> {
    let mut out = Vec::new();
    let regenerating = openings_with(def, &|e| matches!(e, Effect::Regenerate(_)));
    if !regenerating.is_empty() {
        out.push(Followed {
            witness: &DESTROY_ALL_CREATURES,
            only: Some(regenerating),
            then: Some(ME.casts(names::DAY_OF_JUDGMENT)),
        });
    }
    out.extend(target_shields(def).into_iter().map(|witness| Followed {
        witness,
        only: None,
        then: None,
    }));
    out.extend(
        super::aggregates::late_aggregate_witnesses(def)
            .into_iter()
            .map(|witness| Followed {
                witness,
                only: None,
                then: None,
            }),
    );
    out.extend(
        super::library::late_library_witnesses(def)
            .into_iter()
            .map(|witness| Followed {
                witness,
                only: None,
                then: None,
            }),
    );
    out.extend(prevention_followed(def));
    out.extend(
        super::damage::late_damage_witnesses(def)
            .into_iter()
            .chain(super::modified::late_modified_witnesses(def))
            .chain(super::library::late_count_witnesses(def))
            .chain(super::historic::late_historic_witnesses(def))
            .map(|witness| Followed {
                witness,
                only: None,
                then: None,
            }),
    );
    out
}

/// Renown only prevents the next trigger. A permission from a saddle attack
/// is visible once the player casts the card the trigger exiled.
pub(super) fn combat_sequence(
    def: &'static CardDef,
    ability: &Ability,
    event: TriggerEvent,
    out: &mut Vec<Opening>,
) {
    let in_play = |label| Opening::new(def, Place::Battlefield(FaceIx::FRONT), label);
    let mut opening;
    match event {
        TriggerEvent::DealsDamage { .. } if ability.renown_count().is_some() => {
            // A second hit shows whether the first hit made this creature renowned.
            opening = in_play("deal combat damage in two consecutive turns");
            opening.start = opening.start.at(TURN - 2, P0, TurnStep::PrecombatMain);
            opening.start.setup.players[P1.index()].permanents = &[];
            opening.stimuli.push(Stimulus::AttackThrough(TURN));
        }
        TriggerEvent::Attacks
            if has_effect(ability, &|e| {
                matches!(
                    e,
                    Effect::PermitCast { .. } | Effect::PermitCastFreeFor { .. }
                )
            }) =>
        {
            let Some(i) = def
                .front()
                .abilities
                .iter()
                .position(|a| a.saddle_value().is_some())
            else {
                return;
            };
            opening = in_play("saddle before attacking and play the exiled card");
            opening.permanent(P0, props::GREEN_CREATURE.card);
            opening.start.setup.players[P1.index()].permanents = &[];
            let spell = props::COLORLESS_CREATURE.card;
            let mine = &mut opening.start.setup.players[P0.index()];
            mine.library = Vec::leak([&[spell], mine.library].concat());
            opening.stimuli.extend([
                Stimulus::Try(Action::activate(
                    P0,
                    def.name,
                    u8::try_from(i).expect("a face has fewer than 256 abilities"),
                )),
                Stimulus::PassUntil(TURN, TurnStep::PostcombatMain),
                Stimulus::CastFrom(P0, spell, Zone::Exile),
            ]);
        }
        _ => return,
    }
    opening.stimuli.push(Stimulus::Keep);
    out.push(opening);
}

/// The X that a generated run pays for a card with "Suspend X".
const SUSPENDED_X: u8 = 2;

/// How many time counters a generated run suspends a card with, if `ability` is suspend's special
/// action: its N, or two where the card says X.
pub(in crate::derive) fn time_counters(ability: &Ability) -> Option<u8> {
    (ability.suspend_time()).or_else(|| ability.is_suspend_x().then_some(SUSPENDED_X))
}

/// What suspend's special action costs in a generated run: its cost, with the X of the run as
/// generic mana.
pub(in crate::derive) fn suspend_mana(ability: &Ability) -> ManaCost {
    let mana = ability.cost().mana;
    ManaCost {
        generic: mana.generic + mana.x * SUSPENDED_X,
        x: 0,
        ..mana
    }
}

/// Takes suspend's special action `ability`, number `index` of the card. Where the card says X,
/// the player chooses the X of the run.
pub(in crate::derive) fn take_suspend(
    opening: &mut Opening,
    def: &'static CardDef,
    index: u8,
    ability: &Ability,
) {
    (opening.stimuli).push(Stimulus::Try(Action::activate(P0, def.name, index)));
    if ability.is_suspend_x() {
        opening.stimuli.push(Stimulus::Aim(ME.x(SUSPENDED_X)));
    }
}

/// Gives player 0 the lands that pay for `ability`, a suspend with X, which the usual lands may not
/// pay for with the X of the run.
pub(in crate::derive) fn fund_suspend(
    opening: &mut Opening,
    def: &'static CardDef,
    ability: &Ability,
) {
    if ability.is_suspend_x()
        && let Some(lands) = lands_for_mana_spent(suspend_mana(ability), ManaCost::NONE)
    {
        opening.fund(def, &lands);
    }
}

/// The counters on a suspended card in exile aren't in the final snapshot. Wait
/// for the last one, then give a creature cast this way the chance to attack.
pub(super) fn suspend(
    def: &'static CardDef,
    (index, ability): (u8, &Ability),
    turns: u8,
    out: &mut Vec<Opening>,
) {
    let mut opening = Opening::new(
        def,
        Place::Hand,
        "cast on removal of the last time counter and attack",
    );
    opening.start = opening.start.at(1, P0, TurnStep::PrecombatMain);
    opening.start = opening
        .start
        .hand(P0, Vec::leak(vec![def.name]))
        .hand(P1, &[]);
    for player in &mut opening.start.setup.players {
        player.library = &[names::ISLAND; 12];
    }
    opening.start.setup.players[P1.index()].permanents = &[];
    fund_suspend(&mut opening, def, ability);
    take_suspend(&mut opening, def, index, ability);
    let last = 1 + u16::from(turns) * 2;
    opening
        .stimuli
        .push(Stimulus::PassUntil(last, TurnStep::EndOfCombat));
    out.push(opening);

    // Without a time counter the card is not suspended. An extra upkeep trigger
    // would ask the player to order it with the permanent's trigger.
    let mut empty = Opening::new(def, Place::Exile, "reach upkeep without a time counter");
    empty.start = empty.start.at(TURN - 1, P1, TurnStep::PostcombatMain);
    empty.permanent(P0, names::COPPER_TABLET);
    empty.admit(def, names::COPPER_TABLET);
    empty
        .stimuli
        .extend([Stimulus::PassUntil(TURN, TurnStep::Upkeep), Stimulus::Keep]);
    out.push(empty);
}
