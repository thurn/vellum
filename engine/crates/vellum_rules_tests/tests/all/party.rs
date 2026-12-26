//! A party counted from a stack of tokens in `State<Large>` ([CR 700.8b]): by an instruction, by
//! the layers on the battlefield, and for a card in another zone.
//!
//! [CR 700.8b]: https://yawgatog.com/resources/magic-rules/#R7008b

use vellum_card::prelude::*;

use super::LAND;
use super::stacks::{
    activate_and_resolve, large_game_of, put_token_stack_on_battlefield, refresh_and_decide,
};
use crate::facade::{CardTable, Decklist};

/// A token that is both a Cleric and a Wizard.
static CLERIC_WIZARD: CardDef = card(
    "Test Cleric Wizard Token",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .subtypes(Subtypes::of(&[Subtype::Cleric, Subtype::Wizard]))
        .power_toughness(1, 1)],
);

/// "This creature's power is equal to the number of creatures in your party."
static PARTY_POWER: CardDef = card(
    "Test Party Power",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(0, 1)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[power_is(&Amount::Party(Players::You))],
        })])],
);

/// "{0}: You gain life equal to the number of creatures in your party."
static PARTY_LIFE: CardDef = CardDef {
    tokens: &[&CLERIC_WIZARD],
    ..card(
        "Test Party Life",
        &[Face::EMPTY
            .types(Types::ARTIFACT)
            .abilities(&[Ability::activated(Cost::NONE).effect(&Effect::GainLife {
                player: Players::You,
                amount: Amount::Party(Players::You),
            })])],
    )
};

static CARDS: CardTable = CardTable::new(&[&LAND, &PARTY_POWER, &PARTY_LIFE]);

const DECK: &Decklist = &[
    (52, "Test Land"),
    (4, "Test Party Power"),
    (4, "Test Party Life"),
];

/// One Cleric Wizard token fills one place of a party, and each further token of its stack is
/// another creature, so two or more fill both places.
#[test]
fn a_stack_of_two_type_tokens_fills_two_places() {
    for (tokens, party) in [(1, 1), (2, 2), (1_000, 2)] {
        let (t, mut s) = large_game_of(&CARDS, DECK);
        let p0 = refresh_and_decide(&t, &mut s).player;
        put_token_stack_on_battlefield(&t, &mut s, p0, &PARTY_LIFE, 1);
        put_token_stack_on_battlefield(&t, &mut s, p0, &CLERIC_WIZARD, tokens);
        let on_battlefield = put_token_stack_on_battlefield(&t, &mut s, p0, &PARTY_POWER, 1);

        let before = s.player(p0).life();
        activate_and_resolve(&t, &mut s, 0);
        assert_eq!(s.player(p0).life(), before + party, "{tokens} tokens");
        assert_eq!(s.power(&t, on_battlefield), party, "{tokens} tokens");
        let in_library = *(s.library(p0).iter())
            .find(|&&slot| s.definition_name(&t, slot) == "Test Party Power")
            .expect("a Test Party Power in the library");
        assert_eq!(s.power(&t, in_library), party, "{tokens} tokens");
    }
}
