//! Generated openings that need an opponent's turn or a spell targeting the source.

use vellum_card::{
    CardDef, CastingOption, Castings, Condition, CostAction, CostPart, Effect, Filter, Governed,
    Objects, Players, RuleChange, Stat, TargetKind, Types, When, Zone,
};
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{Action, P0, P1, Permanent};

use super::opening::{Opening, matches};
use crate::derive::play::Stimulus;
use crate::derive::position::{LAST_TURN, Place};
use crate::{CARDS, names, props};

pub(in crate::derive) fn openings(def: &'static CardDef) -> Vec<Opening> {
    let mut openings = Vec::new();
    for face_ix in def.printed_face_ixs() {
        let face = def.face(face_ix);
        for (option_index, option) in face.casting.iter().enumerate() {
            if matches!(
                option,
                CastingOption::Alternative { condition: Some(Condition::Not(condition)), .. }
                    if **condition == Condition::TurnOf(Players::You)
            ) {
                let mut opening = opponent_lead(
                    def,
                    "pay an alternative cost on the opponent's turn",
                    props::ARTIFACT.card,
                );
                add_pitch_cards(def, &mut opening, option.parts());
                opening.stimuli.push(Stimulus::TryRespond(
                    P0,
                    Action::Cast {
                        player: P0,
                        card: def.name,
                        face: face_ix,
                        costs: Castings::only(
                            u8::try_from(option_index).expect("casting option index"),
                        ),
                    },
                ));
                openings.push(opening);
            }
        }
        if face.abilities.iter().any(|ability| {
            matches!(
                ability.rule(),
                Some(RuleChange {
                    what: Governed::Counter(Objects::This),
                    when: When::Never,
                    ..
                })
            )
        }) {
            let cast = Action::cast_face(P0, def.name, face_ix);
            let needs_spell = face.abilities.iter().any(|ability| {
                ability
                    .targets()
                    .iter()
                    .any(|target| target.kind == TargetKind::Spell)
            });
            let mut opening = if needs_spell {
                let mut opening = opponent_lead(
                    def,
                    "respond with a spell that can't be countered",
                    props::ARTIFACT.card,
                );
                opening.stimuli.push(Stimulus::TryRespond(P0, cast));
                opening
            } else {
                let mut opening =
                    Opening::new(def, Place::Hand, "cast a spell that can't be countered");
                let setup = &mut opening.start.setup.players[P0.index()];
                let mut permanents = setup.permanents.to_vec();
                let required_mana = usize::from(face.cost.mana_value());
                let extra = required_mana.saturating_sub(permanents.len());
                permanents.extend(std::iter::repeat_n(Permanent::new(names::PLAINS), extra));
                setup.permanents = Vec::leak(permanents);
                opening.stimuli.push(Stimulus::Try(cast));
                opening
            };
            opening.stimuli.extend([
                Stimulus::TryRespond(P1, Action::cast(P1, props::INSTANT.card)),
                Stimulus::Aim(Action::choose(
                    P1,
                    DecisionKind::Target,
                    def.face_name(face_ix),
                )),
            ]);
            openings.push(opening);
        }
        let response = Stimulus::TryRespond(P0, Action::cast_face(P0, def.name, face_ix));
        if face.spell_ability().is_some_and(needs_red_lead) {
            let lead = names::MONSS_GOBLIN_RAIDERS;
            let mut opening = opponent_lead(def, "respond to a red spell", lead);
            opening.permanent(P1, names::MOUNTAIN);
            opening.admit(def, lead);
            opening.stimuli.push(response);
            openings.push(opening);
        }
        if face.spell_ability().is_some_and(needs_colorless_lead) {
            let mut opening = opponent_lead(
                def,
                "respond to a colorless spell",
                props::COLORLESS_CREATURE.card,
            );
            opening.stimuli.push(response);
            openings.push(opening);
        }
    }
    openings.extend(face_spell_targets_by_mana_value(def));
    openings
}

/// The ordinary leads are white or blue. A spell that checks for red at
/// resolution needs another spell on the stack to exercise its counter effect.
fn needs_red_lead(ability: &vellum_card::Ability) -> bool {
    crate::derive::instructions(ability).any(|(effect, targets)| {
        let Effect::If {
            condition: Condition::Is(Objects::Target(spec), filter),
            ..
        } = effect
        else {
            return false;
        };
        targets[spec.index()].kind.spells() && *filter == Filter::Colors(vellum_card::Colors::RED)
    })
}

/// A free spell satisfies a colorless restriction and leaves the opponent mana to pay
/// an "unless" cost. Countering your own spell cannot distinguish who is asked to pay.
fn needs_colorless_lead(ability: &vellum_card::Ability) -> bool {
    crate::derive::instructions(ability).any(|(effect, targets)| {
        targets
            .iter()
            .any(|target| target.kind.spells() && target.filter == Filter::Colorless)
            || matches!(
                effect,
                Effect::Unless { player: Players::ControllerOf(Objects::Target(spec)), .. }
                    if targets[spec.index()].kind.spells()
            )
    })
}

/// Whether a filter restricts by mana value, however deeply it is combined.
fn restricts_mana_value(filter: Filter) -> bool {
    match filter {
        Filter::Stat {
            stat: Stat::ManaValue,
            ..
        } => true,
        Filter::Not(inner) => restricts_mana_value(*inner),
        Filter::All(parts) | Filter::AnyOf(parts) => parts.iter().any(|&p| restricts_mana_value(p)),
        _ => false,
    }
}

/// A spell ability that targets a spell by its mana value, as a counterspell for mana value
/// four or greater does, responds to a spell of the opponent's that the filter accepts. The
/// default leads, a sorcery and a vanilla creature, cost too little for such a filter.
fn face_spell_targets_by_mana_value(def: &'static CardDef) -> Vec<Opening> {
    let mut openings = Vec::new();
    for face_ix in def.printed_face_ixs() {
        let face = def.face(face_ix);
        let Some(filter) = face.spell_ability().and_then(|ability| {
            ability
                .targets()
                .iter()
                .find(|t| t.kind.spells() && restricts_mana_value(t.filter))
                .map(|t| t.filter)
        }) else {
            continue;
        };
        // The first prop that the filter accepts and the opponent can afford with a few lands:
        // a scenario names only its card, its tokens, basic lands and props.
        let Some(lead) = props::ALL
            .iter()
            .filter_map(|prop| CARDS.get(prop.card))
            .find(|card| {
                let front = card.front();
                card.name != def.name
                    && !front.types.contains(Types::LAND)
                    && !front.types.intersects(Types::INSTANT.union(Types::SORCERY))
                    && front.cost.mana_value() <= 6
                    && matches(filter, card, P1, Zone::Stack)
            })
        else {
            continue;
        };
        let mut opening = opponent_lead(def, "respond to an expensive spell", lead.name);
        let setup = &mut opening.start.setup.players[P1.index()];
        let mut permanents = setup.permanents.to_vec();
        let needed = usize::from(lead.front().cost.mana_value()).saturating_sub(permanents.len());
        permanents.extend(std::iter::repeat_n(Permanent::new(names::PLAINS), needed));
        setup.permanents = Vec::leak(permanents);
        opening.stimuli.push(Stimulus::TryRespond(
            P0,
            Action::cast_face(P0, def.name, face_ix),
        ));
        openings.push(opening);
    }
    openings
}

/// Keep the starting hand when it already contains a card that can pay the exile cost.
fn add_pitch_cards(def: &CardDef, opening: &mut Opening, parts: &[CostPart]) {
    for part in parts {
        let CostPart::Chosen(CostAction::Exile, chosen) = part else {
            continue;
        };
        if chosen.zone != Zone::Hand {
            continue;
        }
        let eligible = |name: &str| {
            name != def.name
                && CARDS
                    .get(name)
                    .is_some_and(|card| matches(chosen.filter, card, P0, Zone::Hand))
        };
        let hand = opening.start.setup.players[P0.index()].hand;
        if !hand.iter().any(|card| eligible(card))
            && let Some(prop) = props::ALL.iter().find(|prop| eligible(prop.card))
        {
            opening.hand(P0, prop.card);
        }
    }
}

/// Give the active opponent a spell with no cast-time choices for the source to answer.
/// Leave Counterspell available so the walk records passing priority to resolve the
/// response even when the caster had no choices to make while paying for it.
fn opponent_lead(def: &'static CardDef, label: &str, lead: &'static str) -> Opening {
    let mut opening = Opening::new(def, Place::Hand, label);
    opening.start = opening
        .start
        .at(LAST_TURN, P1, TurnStep::PrecombatMain)
        .hand(P1, Vec::leak(vec![lead, props::INSTANT.card]));
    let setup = &mut opening.start.setup.players[P1.index()];
    // XMage untaps the active player's permanents at the start of a scenario.
    let mut permanents = setup.permanents.to_vec();
    for permanent in &mut permanents {
        permanent.tapped = false;
    }
    permanents.push(Permanent::new(names::PLAINS));
    setup.permanents = Vec::leak(permanents);
    opening.stimuli.push(Stimulus::Act(Action::cast(P1, lead)));
    opening
}
