//! "That many" after a stack of identical tokens leaves the battlefield: every token left.

use vellum_card::definition::Shape;
use vellum_card::effect::build::{
    create_tokens_arriving, destroy, each_player, exile, exile_linked, for_each_object, matching,
    permanents, return_to_hand, sacrifice, sequence, that_player, those,
};
use vellum_card::prelude::creature_you_control;
use vellum_card::{Ability, Amount, Arrival, CardDef, Effect, Face, Filter, Players, Types, Zone};

use crate::facade::{CardTable, Decklist};

use super::LAND;
use super::stacks::{
    cast_the_spell, large_game_of, put_token_stack_on_battlefield, refresh_and_decide,
};

const GAIN: Effect = Effect::GainLife {
    player: Players::You,
    amount: Amount::ThatMany,
};

/// An instant: "[Do something to] each creature you control. You gain 1 life for each."
macro_rules! departure {
    ($card:ident, $name:literal, $leave:expr) => {
        static $card: CardDef = CardDef {
            name: $name,
            shape: Shape::Single,
            faces: &[Face {
                types: Types::INSTANT,
                has_mana_cost: true,
                abilities: &[Ability::spell().effect(&sequence(&[$leave, GAIN]))],
                ..Face::EMPTY
            }],
            tokens: &[],
        };
    };
}

departure!(
    EXILE,
    "Test Exile",
    exile(permanents(creature_you_control()))
);
departure!(
    EXILE_LINKED,
    "Test Linked Exile",
    exile_linked(permanents(creature_you_control()))
);
departure!(
    DESTROY,
    "Test Destroy",
    destroy(permanents(creature_you_control()))
);
departure!(
    SACRIFICE,
    "Test Sacrifice",
    sacrifice(permanents(creature_you_control()))
);
departure!(
    BOUNCE,
    "Test Bounce",
    return_to_hand(permanents(creature_you_control()))
);

static SPIRIT: CardDef = CardDef {
    name: "Test Departure Spirit",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "Destroy each creature. For each creature destroyed this way, its controller creates a
/// token."
static REPLACE: CardDef = CardDef {
    name: "Test Replacing Destroy",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::INSTANT,
        has_mana_cost: true,
        abilities: &[Ability::spell().effect(&sequence(&[
            destroy(permanents(creature_you_control())),
            create_tokens_arriving(
                each_player(),
                &SPIRIT,
                Amount::ThoseOf(that_player()),
                Arrival::NONE,
            ),
        ]))],
        ..Face::EMPTY
    }],
    tokens: &[&SPIRIT],
};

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

/// "Destroy each creature you control. You gain 1 life for each of those in a graveyard."
static COUNT_GRAVEYARD: CardDef = CardDef {
    name: "Test Count Destroyed Graveyard",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::INSTANT,
        has_mana_cost: true,
        abilities: &[Ability::spell().effect(&sequence(&[
            destroy(permanents(creature_you_control())),
            Effect::GainLife {
                player: Players::You,
                amount: Amount::Count(&matching(&those(), Filter::InZone(Zone::Graveyard))),
            },
        ]))],
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "Destroy each creature you control. For each of those, its controller gains 1 life."
static EACH_DESTROYED: CardDef = CardDef {
    name: "Test For Each Destroyed",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::INSTANT,
        has_mana_cost: true,
        abilities: &[Ability::spell().effect(&sequence(&[
            destroy(permanents(creature_you_control())),
            for_each_object(
                those(),
                &Effect::GainLife {
                    player: Players::ControllerOf(vellum_card::Objects::Each),
                    amount: Amount::Fixed(1),
                },
            ),
        ]))],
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
    &REPLACE,
    &COUNT_GRAVEYARD,
    &EACH_DESTROYED,
    &SPIRIT,
]);

const DECK: &Decklist = &[
    (24, "Test Land"),
    (4, "Test Replacing Destroy"),
    (4, "Test Count Destroyed Graveyard"),
    (4, "Test For Each Destroyed"),
    (4, "Test Departing Token"),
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

#[test]
fn its_controller_counts_each_token_of_a_destroyed_stack() {
    let (t, mut s) = large_game_of(&CARDS, DECK);
    let caster = refresh_and_decide(&t, &mut s).player;
    let stack = put_token_stack_on_battlefield(&t, &mut s, caster, &TOKEN, 7);
    cast_the_spell(&t, &mut s, "Test Replacing Destroy", stack);
    let tokens: u64 = (s.battlefield().iter())
        .map(|&slot| s.multiplicity(slot))
        .sum();
    assert_eq!(tokens, 7);
}

#[test]
fn count_of_those_in_graveyard_counts_each_token_of_a_destroyed_stack() {
    let (t, mut s) = large_game_of(&CARDS, DECK);
    let caster = refresh_and_decide(&t, &mut s).player;
    let stack = put_token_stack_on_battlefield(&t, &mut s, caster, &TOKEN, 7);
    let life = vellum_kernel::Number::to_i64(s.player(caster).life());
    cast_the_spell(&t, &mut s, "Test Count Destroyed Graveyard", stack);
    let gained = vellum_kernel::Number::to_i64(s.player(caster).life()) - life;
    assert_eq!(gained, 7);
}

#[test]
fn for_each_object_repeats_for_each_token_of_a_destroyed_stack() {
    let (t, mut s) = large_game_of(&CARDS, DECK);
    let caster = refresh_and_decide(&t, &mut s).player;
    let stack = put_token_stack_on_battlefield(&t, &mut s, caster, &TOKEN, 7);
    let life = vellum_kernel::Number::to_i64(s.player(caster).life());
    cast_the_spell(&t, &mut s, "Test For Each Destroyed", stack);
    let gained = vellum_kernel::Number::to_i64(s.player(caster).life()) - life;
    assert_eq!(gained, 7);
}
