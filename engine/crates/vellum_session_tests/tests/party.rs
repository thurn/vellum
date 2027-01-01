//! The party that a card shows beside it: its size, and the creature types that would add to it.

use vellum_cards::names::{
    ACQUISITIONS_EXPERT, ARCHPRIEST_OF_IONA, CANYON_MINOTAUR, GRIZZLY_BEARS, KABIRA_OUTRIDER,
    KEEPERS_OF_THE_FAITH, MOUNTAIN, PLAINS, SEA_GATE_COLOSSUS, SEAFLOOR_STALKER,
    SPOILS_OF_ADVENTURE, SQUAD_COMMANDER, TOLARIAN_SCHOLAR, TRITON_SHORETHIEF, WANDERING_MAGE,
};
use vellum_engine::{Observation, Seat, TurnStep};
use vellum_scenario::prelude::ME;
use vellum_scenario::{Action, P0, P1, Scenario};
use vellum_session::StopsSetting;
use vellum_session::protocol::{Moment, PlayerView, StackItem, ZoneName, player_view};

const BASE: Scenario = Scenario::new("party")
    .at(3, P0, TurnStep::PrecombatMain)
    .library(P0, &[PLAINS; 6])
    .library(P1, &[PLAINS; 6]);

/// What `viewer` sees of `scenario` as it starts.
fn view(scenario: &Scenario, viewer: Seat) -> PlayerView {
    let (table, mut state) = vellum_scenario::position(&vellum_cards::CARDS, scenario).unwrap();
    vellum_engine::rederive(&mut state, &table).unwrap();
    let observed = Observation::new(&state, viewer);
    player_view(&table, observed, Moment::Playing, StopsSetting::SMART, &[])
}

/// The party that the card `name` shows in `view`: its size and its openings.
fn party(view: &PlayerView, name: &str) -> Option<(u8, Vec<String>)> {
    let named =
        |object: &&vellum_session::protocol::ObjectView| object.name.as_deref() == Some(name);
    let object = view.objects.iter().find(named).expect("the card is seen");
    let party = object.party.as_ref()?;
    Some((party.size, party.openings.clone()))
}

fn shown(size: u8, openings: &[&str]) -> (u8, Vec<String>) {
    (size, openings.iter().map(ToString::to_string).collect())
}

/// Both players see the party of a permanent's controller, whichever of them that is. A creature
/// that counts no party shows none.
#[test]
fn a_permanent_shows_its_controllers_party_to_both_players() {
    let scenario = BASE
        .battlefield(
            P0,
            &[ARCHPRIEST_OF_IONA, TRITON_SHORETHIEF, TRITON_SHORETHIEF],
        )
        .battlefield(P1, &[SQUAD_COMMANDER, GRIZZLY_BEARS]);
    for viewer in [P0, P1] {
        let view = view(&scenario, viewer);
        assert_eq!(
            party(&view, ARCHPRIEST_OF_IONA),
            Some(shown(2, &["Warrior", "Wizard"]))
        );
        assert_eq!(
            party(&view, SQUAD_COMMANDER),
            Some(shown(1, &["Cleric", "Rogue", "Wizard"]))
        );
        assert_eq!(party(&view, TRITON_SHORETHIEF), None);
        assert_eq!(party(&view, GRIZZLY_BEARS), None);
    }
}

/// A Cleric Wizard fills either place, so another Cleric or Wizard would add to the party.
#[test]
fn a_creature_of_two_party_types_leaves_both_open() {
    let scenario = BASE
        .battlefield(P0, &[WANDERING_MAGE])
        .hand(P0, &[KABIRA_OUTRIDER]);
    assert_eq!(
        party(&view(&scenario, P0), KABIRA_OUTRIDER),
        Some(shown(1, &["Cleric", "Rogue", "Warrior", "Wizard"]))
    );
}

/// A full party has no type to add. An empty one is 0.
#[test]
fn a_full_party_has_no_openings_and_an_empty_one_is_zero() {
    let hand = BASE.hand(P0, &[KABIRA_OUTRIDER]);
    let full = hand.battlefield(
        P0,
        &[
            KEEPERS_OF_THE_FAITH,
            TRITON_SHORETHIEF,
            CANYON_MINOTAUR,
            TOLARIAN_SCHOLAR,
        ],
    );
    assert_eq!(
        party(&view(&full, P0), KABIRA_OUTRIDER),
        Some(shown(4, &[]))
    );
    assert_eq!(
        party(&view(&hand, P0), KABIRA_OUTRIDER),
        Some(shown(0, &["Cleric", "Rogue", "Warrior", "Wizard"]))
    );
}

/// The count is found wherever a card has it: in an effect, in what lowers the cost of a spell or
/// of an ability, and in a condition. The other player does not know the cards in the hand.
#[test]
fn every_way_of_counting_a_party_shows_it_in_hand() {
    const HAND: &[&str] = &[
        ACQUISITIONS_EXPERT,
        ARCHPRIEST_OF_IONA,
        SEA_GATE_COLOSSUS,
        SEAFLOOR_STALKER,
        SPOILS_OF_ADVENTURE,
        SQUAD_COMMANDER,
    ];
    let scenario = BASE.hand(P0, HAND).battlefield(P0, &[CANYON_MINOTAUR]);
    let mine = view(&scenario, P0);
    for name in HAND {
        let size = party(&mine, name).map(|(size, _)| size);
        assert_eq!(size, Some(1), "{name}");
    }
    let theirs = view(&scenario, P1);
    assert!(theirs.objects.iter().all(|object| object.party.is_none()));
}

/// The badge of a spell counts without the spell, and the badges of the permanent and of its
/// ability on the stack count it once it has entered.
#[test]
fn a_spell_and_its_ability_on_the_stack_show_the_party() {
    const CAST: Scenario = BASE
        .battlefield(
            P0,
            &[PLAINS, PLAINS, PLAINS, PLAINS, MOUNTAIN, TRITON_SHORETHIEF],
        )
        .hand(P0, &[SQUAD_COMMANDER])
        .actions(&[ME.casts(SQUAD_COMMANDER), Action::Resolve, Action::Resolve]);
    let mut spells = Vec::new();
    let mut abilities = Vec::new();
    vellum_scenario::visit(&vellum_cards::CARDS, &CAST, |table, state, _| {
        for viewer in [P0, P1] {
            let observed = Observation::new(state, viewer);
            let view = player_view(table, observed, Moment::Playing, StopsSetting::SMART, &[]);
            for object in &view.objects {
                if object.zone == ZoneName::Stack {
                    spells.push((viewer, object.party.as_ref().map(|party| party.size)));
                }
            }
            for item in &view.stack {
                if let StackItem::Ability { party, .. } = item {
                    abilities.push((viewer, *party));
                    assert_eq!(
                        self::party(&view, SQUAD_COMMANDER),
                        Some(shown(2, &["Cleric", "Wizard"]))
                    );
                }
            }
        }
    })
    .unwrap();
    for viewer in [P0, P1] {
        assert!(spells.contains(&(viewer, Some(1))), "{spells:?}");
        assert!(abilities.contains(&(viewer, Some(2))), "{abilities:?}");
    }
    assert!(
        !spells.iter().any(|(_, party)| party.is_none()),
        "{spells:?}"
    );
}
