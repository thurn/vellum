//! A party counted from a stack of tokens in `State<Large>` ([CR 700.8b]): by an instruction, by
//! the layers on the battlefield, and for a card in another zone. Also one that a player chooses
//! from such a stack.
//!
//! [CR 700.8b]: https://yawgatog.com/resources/magic-rules/#R7008b

use vellum_card::prelude::*;

use super::LAND;
use super::stacks::{
    activate_and_resolve, large_game_of, put_token_stack_on_battlefield, refresh_and_decide,
};
use crate::facade::{
    CardTable, Choice, DecisionKind, Decklist, Opt, Replay, Scratch, Step, apply, next,
};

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

/// "{0}: Each player chooses a party from among creatures they control, then sacrifices the rest."
static PARTY_CHOICE: CardDef = CardDef {
    tokens: &[&CLERIC_WIZARD],
    ..card(
        "Test Party Choice",
        &[Face::EMPTY
            .types(Types::ARTIFACT)
            .abilities(&[Ability::activated(Cost::NONE)
                .effect(&choose_party_and_sacrifice_rest(Players::EachPlayer))])],
    )
};

static CARDS: CardTable = CardTable::new(&[&LAND, &PARTY_POWER, &PARTY_LIFE]);
static CHOICE_CARDS: CardTable = CardTable::new(&[&LAND, &PARTY_CHOICE]);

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

/// A player asked for a party is asked about each creature type that one of their creatures has,
/// by name. A token chosen from a stack leaves the others, so one stack fills both places, and
/// the tokens left over are sacrificed.
#[test]
fn a_party_chosen_from_one_stack_takes_a_token_for_each_type() {
    let deck: &Decklist = &[(56, "Test Land"), (4, "Test Party Choice")];
    let (t, mut s) = large_game_of(&CHOICE_CARDS, deck);
    let me = refresh_and_decide(&t, &mut s).player;
    put_token_stack_on_battlefield(&t, &mut s, me, &PARTY_CHOICE, 1);
    put_token_stack_on_battlefield(&t, &mut s, me, &CLERIC_WIZARD, 1_000);

    let mut x = Scratch::new();
    let mut asked = Vec::new();
    let mut activated = false;
    loop {
        let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
            panic!("the game goes on");
        };
        if activated && d.kind == DecisionKind::Priority && s.stack().is_empty() {
            break;
        }
        let picks = d.kind == DecisionKind::ChooseUpTo;
        if picks {
            let ability = &PARTY_CHOICE.faces[0].abilities[0];
            asked.push(d.filter.and_then(|ix| ability.filter_at(ix)));
        }
        let at = (0..)
            .map_while(|i| d.candidates.option(Choice::at(i)))
            .position(|opt| match opt {
                Opt::Activate { .. } => !activated,
                Opt::Object(_) => picks,
                Opt::Pass => activated,
                _ => false,
            })
            .expect("an answer");
        activated = true;
        apply(&mut s, &t, &mut x, &mut Replay, Choice::at(at));
    }
    assert_eq!(
        asked,
        [Subtype::Cleric, Subtype::Wizard].map(|subtype| Some(Filter::Subtype(subtype)))
    );
    let left: u64 = (s.battlefield().iter())
        .filter(|&&slot| s.types(&t, slot).contains(Types::CREATURE))
        .map(|&slot| s.multiplicity(slot))
        .sum();
    assert_eq!(left, 2);
}
