//! What makes a card worth playing with a creature of player 0's own: a static ability over
//! the creatures its controller controls, or a casting option that sacrifices one.

use crate::derive::play::{Stimulus, direct_action};
use crate::derive::recipe::Opening;
use crate::{derive::Place, props};
use vellum_card::{Node, Subject, TriggerEvent};
use vellum_engine::Zone;
use vellum_engine::card::{
    Ability, Behavior, CardDef, CostAction, CostPart, Effect, Filter, Objects, Players, Types,
};
use vellum_scenario::{Action, P0, P1, Scenario};

/// Whether a casting option of a face sacrifices a creature, as Vicious Offering's "Kicker—
/// Sacrifice a creature" and casualty do: a creature of the caster's lets the option be
/// chosen, and the casts with and without it both play.
pub(super) fn sacrifices_a_creature_to_cast(def: &CardDef) -> bool {
    def.faces
        .iter()
        .flat_map(|face| face.casting.iter().flat_map(|option| option.parts()))
        .any(|part| {
            matches!(part, CostPart::Chosen(CostAction::Sacrifice, chosen)
                if matches!(chosen.filter, Filter::Types(types) if types.intersects(Types::CREATURE)))
        })
}

/// Whether a static ability affects creatures its controller controls.
pub(super) fn affects_own_creatures(ability: &Ability) -> bool {
    let Some(Objects::All {
        zone: Zone::Battlefield,
        filter,
    }) = ability.layer().map(|layer| layer.affected)
    else {
        return false;
    };
    let mut creature = false;
    let mut own = false;
    filter.walk(&mut |node| match node {
        Node::Filter(Filter::Types(types)) => creature |= types.intersects(Types::CREATURE),
        Node::Filter(Filter::Whose(Players::You)) => own = true,
        _ => {}
    });
    creature && own
}

/// A face may require its caster to have cast another spell this turn.
pub(super) fn needs_prior_spell(def: &CardDef) -> bool {
    def.faces.iter().any(|face| {
        face.cast_condition.is_some_and(|c| {
            c.any(&|part| *part == vellum_card::Condition::CAST_ANOTHER_SPELL_THIS_TURN)
        })
    })
}

/// With just one creature card exiled, the game returns it without asking who chooses.
/// Put two different creatures in exile so the choice has to go to the right player.
pub(in crate::derive) fn with_exiled_choices(
    def: &CardDef,
    place: Place,
    start: &Scenario,
) -> Option<Scenario> {
    let Place::Battlefield(face) = place else {
        return None;
    };
    let chooses_exiled_creature = |e: &Effect| {
        matches!(e,
            Effect::Choose {
                among: Objects::Matching(Objects::ExiledWithThis, Filter::Types(types)), ..
            } if types.intersects(Types::CREATURE)
        )
    };
    if !def
        .face(face)
        .abilities
        .iter()
        .any(|a| matches!(a.body(), Behavior::Data(effect) if effect.any(&chooses_exiled_creature)))
    {
        return None;
    }
    let mut scenario = *start;
    let mut mine = scenario.setup.players[0].permanents.to_vec();
    let source = mine.iter_mut().find(|p| p.card == def.name)?;
    *source = source.exiled_with(&[props::VANILLA.card, props::GREEN_CREATURE.card]);
    scenario.setup.players[0].permanents = Vec::leak(mine);
    Some(scenario)
}

/// With a choice from your own hand, choosing your card still works if a mutant
/// also offers the opponent's cards. Leave only the opponent with eligible cards,
/// then the extra choice itself changes the script. Also give the controller a green
/// creature, which neither player normally holds.
pub(super) fn hand_choices(def: &'static CardDef, out: &mut Vec<Opening>) {
    for (i, ability) in def.front().abilities.iter().enumerate() {
        let chooses_from_hand = |e: &Effect| {
            matches!(
                e,
                Effect::Choose {
                    among: Objects::InZoneOf {
                        zone: Zone::Hand,
                        players: Players::You,
                        ..
                    },
                    ..
                }
            )
        };
        if !matches!(ability.body(), Behavior::Data(effect) if effect.any(&chooses_from_hand)) {
            continue;
        }
        let (place, action) = if ability.trigger().is_some_and(|trigger| {
            trigger.event == TriggerEvent::Enters && matches!(trigger.subject, Subject::This)
        }) {
            (Place::Hand, Action::cast(P0, def.name))
        } else if let Some(action) = direct_action(def, i) {
            action
        } else {
            continue;
        };
        for player in [P0, P1] {
            let mut opening = Opening::new(
                def,
                place,
                format!("choose from hand with only {player:?} holding permanent cards"),
            );
            for setup in &mut opening.start.setup.players {
                setup.hand = &[];
            }
            if place == Place::Hand {
                opening.hand(P0, def.name);
            }
            for card in [
                props::GREEN_CREATURE.card,
                props::EQUIPMENT.card,
                crate::names::FOREST,
            ] {
                opening.hand(player, card);
            }
            opening.stimuli.push(Stimulus::Try(action));
            out.push(opening);
        }
    }
}
