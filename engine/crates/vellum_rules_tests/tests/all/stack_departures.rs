//! "That many" after a stack of identical tokens leaves the battlefield: every token left.

use vellum_card::definition::Shape;
use vellum_card::effect::build::{
    destroy, exile, exile_linked, permanents, return_to_hand, sacrifice, sequence,
};
use vellum_card::prelude::creature_you_control;
use vellum_card::{Ability, Amount, CardDef, Effect, Face, Players, Types};

use crate::facade::{CardTable, Decklist};

use super::LAND;
use super::stacks::{
    cast_the_spell, large_game_of, put_token_stack_on_battlefield, refresh_and_decide,
};

const GAIN: Effect = Effect::GainLife {
    player: Players::You,
    amount: Amount::ThatMany,
};

/// "[Do something to] each creature you control. You gain 1 life for each."
const fn spell(name: &'static str, abilities: &'static [Ability]) -> CardDef {
    CardDef {
        name,
        shape: Shape::Single,
        faces: &[Face {
            types: Types::INSTANT,
            has_mana_cost: true,
            abilities,
            ..Face::EMPTY
        }],
        tokens: &[],
    }
}

macro_rules! departure {
    ($card:ident, $name:literal, $leave:expr) => {
        static $card: CardDef = spell(
            $name,
            &[Ability::spell().effect(&sequence(&[$leave, GAIN]))],
        );
    };
}

departure!(EXILE, "Test Exile", exile(permanents(creature_you_control())));
departure!(
    EXILE_LINKED,
    "Test Linked Exile",
    exile_linked(permanents(creature_you_control()))
);
departure!(DESTROY, "Test Destroy", destroy(permanents(creature_you_control())));
departure!(SACRIFICE, "Test Sacrifice", sacrifice(permanents(creature_you_control())));
departure!(BOUNCE, "Test Bounce", return_to_hand(permanents(creature_you_control())));

static TOKEN: CardDef = CardDef {
    name: "Test Departing Token",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        has_mana_cost: true,
        power: Some(1),
        toughness: Some(1),
        ..Face::EMPTY
    }],
    tokens: &[],
};

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &TOKEN,
    &EXILE,
    &EXILE_LINKED,
    &DESTROY,
    &SACRIFICE,
    &BOUNCE,
]);

const DECK: &Decklist = &[
    (40, "Test Land"),
    (4, "Test Exile"),
    (4, "Test Linked Exile"),
    (4, "Test Destroy"),
    (4, "Test Sacrifice"),
    (4, "Test Bounce"),
];

#[test]
fn each_token_of_a_stack_that_leaves_is_counted() {
    for name in [
        "Test Exile",
        "Test Linked Exile",
        "Test Destroy",
        "Test Sacrifice",
        "Test Bounce",
    ] {
        let (t, mut s) = large_game_of(&CARDS, DECK);
        let caster = refresh_and_decide(&t, &mut s).player;
        let stack = put_token_stack_on_battlefield(&t, &mut s, caster, &TOKEN, 7);
        let life = vellum_kernel::Number::to_i64(s.player(caster).life());
        cast_the_spell(&t, &mut s, name, stack);
        let gained = vellum_kernel::Number::to_i64(s.player(caster).life()) - life;
        assert_eq!(gained, 7, "{name}");
    }
}
