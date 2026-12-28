//! "Choose a land of each basic land type, then destroy those lands."

use vellum_card::prelude::*;

use super::LAND;
use super::cast::Game;
use crate::facade::card::ObjectAbility;
use crate::facade::state::ZoneKey;
use crate::facade::{CardTable, Choice, DecisionKind, Opt, Profile};

static DUAL: CardDef = card(
    "Test Island Forest",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::LAND)
        .subtypes(Subtypes::of(&[Subtype::Island, Subtype::Forest]))],
);

static TYPES: [Filter; 2] = [
    Filter::Subtype(Subtype::Island),
    Filter::Subtype(Subtype::Forest),
];

static DESTROYER: CardDef = card(
    "Test Destroyer of Each",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[Ability::activated(Cost::NONE).effect(&sequence(&[
            Effect::Choice(ChoiceEffect::ChooseOneOfEach {
                among: &TYPES,
                prompt: Prompt::new(Purpose::Choose).most(1),
            }),
            destroy(those()),
        ]))])],
);

static CARDS: CardTable = CardTable::new(&[&DUAL, &DESTROYER, &LAND]);
const DECK: &[(u8, &str)] = &[(30, LAND.name), (2, DUAL.name), (1, DESTROYER.name)];

/// Two identical lands are one answer until one of them is chosen: after that, choosing the other
/// for the second type destroys both.
#[test]
fn an_identical_twin_can_be_chosen_for_the_second_land_type() {
    let mut game = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = game.me;
    let source = game.give(me, DESTROYER.name, Zone::Battlefield);
    let first = game.give(me, DUAL.name, Zone::Battlefield);
    let second = game.give(me, DUAL.name, Zone::Battlefield);
    game.pick(Opt::Activate {
        slot: source,
        ability: ObjectAbility::own(0),
    });
    game.pass_both();
    // The Island is taken unasked, the twins being one answer then.
    let d = game.current();
    assert_eq!(d.kind, DecisionKind::ChooseObject, "{d:?}");
    assert_eq!(d.len(), 2, "the chosen land and its twin: {d:?}");
    game.choose(Choice(1));
    let graveyard = game.s.zone(ZoneKey::Of(me, Zone::Graveyard));
    assert!(graveyard.contains(first) && graveyard.contains(second));
}
