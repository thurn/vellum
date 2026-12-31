//! The recipes the scenario generator derives from a card's abilities.

use super::*;
use vellum_card::ManaColor;

#[test]
fn every_event_has_a_recipe() {
    let events = [
        TriggerEvent::Enters,
        TriggerEvent::Dies,
        TriggerEvent::Leaves,
        TriggerEvent::Attacks,
        TriggerEvent::Blocks { what: None },
        TriggerEvent::PlayerAttacks(vellum_card::Declared::ANY),
        Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER.event,
        Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER_OR_PLANESWALKER.event,
        TriggerEvent::Step(TurnStep::Upkeep),
        TriggerEvent::MainPhase,
        TriggerEvent::CreatesTokens,
        TriggerEvent::Casts,
        TriggerEvent::Discards,
        Trigger::draws(Players::EachPlayer).event,
        TriggerEvent::BecomesTarget,
        TriggerEvent::YouBecomeTargetOfSpellOrAbility,
        TriggerEvent::YouBecomeTargetOfSpell,
        TriggerEvent::PutOntoStack,
        TriggerEvent::ChoosesTargets,
        TriggerEvent::Mutates,
        TriggerEvent::State(&Condition::Did),
        TriggerEvent::Chapter { first: 1, last: 1 },
        TriggerEvent::ClassLevel(2),
    ];
    for event in events {
        for subject in [Subject::This, Subject::A(Filter::Any)] {
            assert!(
                !trigger(Trigger::of(event, subject)).is_empty(),
                "{event:?}"
            );
        }
    }
    let events = [
        Replaced::ThisEnters,
        Replaced::Draw(Players::You, vellum_card::Draws::Each),
        Replaced::PutInto(&Filter::Any, Zone::Graveyard),
        Replaced::PutIntoNotCycled(&Filter::HasCycling, Zone::Graveyard),
        Replaced::Enters {
            objects: &Filter::Any,
            not_cast: false,
        },
        Replaced::Enters {
            objects: &Filter::Any,
            not_cast: true,
        },
        Replaced::BeginTurn,
        Replaced::BeginStep(vellum_card::TurnStep::Draw),
        Replaced::ThisDies,
        Replaced::ThisLeaves,
        Replaced::ThisUntapsInUntapStep,
        Replaced::UntapsInUntapStep(&Filter::Any),
        Replaced::Damage(&vellum_card::DamageMatch::ANY),
        Replaced::DamageTo(Players::You),
        Replaced::Tokens {
            players: Players::You,
            first_each_turn: false,
            of: None,
        },
        Replaced::Counters {
            objects: &Filter::Any,
            kind: None,
            only_effects: true,
            by: None,
            players: None,
        },
    ];
    for event in events {
        assert!(!replacement(event).is_empty(), "{event:?}");
    }
    assert!(replacement(Replaced::None).is_empty());
}

/// The scenario funds only the spell's mana cost, so an additional cost would leave it uncast.
#[test]
fn a_spell_chosen_for_a_color_has_no_additional_cost() {
    let wastes = crate::CARDS.get(crate::names::WASTES).expect("Wastes");
    let spells: Vec<_> = ManaColor::ALL
        .into_iter()
        .filter_map(|color| opening::one_colored_spell(wastes, color))
        .collect();
    assert!(spells.len() >= 5, "{spells:?}");
    for name in spells {
        let card = crate::CARDS.get(name).expect("a card of the pool");
        assert!(card.front().additional_cost.is_empty(), "{name}");
    }
}
