// Generated from the card store by `just card header`: notes go below the end marker.
//! Thomil, the Destroyer {3}{B}{B}
//! Legendary Planeswalker — Thomil, loyalty 4
//!
//! +2: Create a 2/2 black Zombie creature token.
//! 0: You may sacrifice a creature. If you do, add {B}{B}{B}.
//! −5: Create a Lord of the Pit token. (It's a {4}{B}{B}{B} 7/7 Demon creature with flying,
//! trample, and "At the beginning of your upkeep, sacrifice another creature. If you can't, this
//! token deals 7 damage to you.")
//! Thomil, the Destroyer can be your commander.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Thomil, the Destroyer
static ZOMBIE: CardDef = Token::ZombieToken.card();

static LORD_OF_THE_PIT: CardDef = unprinted_token_with_cost(
    "Lord of the Pit",
    mana("{4}{B}{B}{B}"),
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Demon]),
    Colors::BLACK,
    Some((7, 7)),
)
.keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
.abilities(&[
    Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
        sacrifice_another(you(), creature()),
        if_then(Condition::Not(&Condition::Did), &deal_damage_to(you(), 7)),
    ])),
])
.named_only()
.card();

pub static CARD: CardDef = Printed::ThomilTheDestroyer
    .abilities(&[
        Ability::activated(Cost::loyalty(2)).effect(&create_tokens(you(), &ZOMBIE, 1)),
        Ability::activated(Cost::loyalty(0)).effect(&sequence(&[
            may(
                you(),
                &sacrifice_chosen(you(), Filter::Types(Types::CREATURE), 1),
            ),
            if_then(
                Condition::Did,
                &add_mana_of_kind(you(), ManaColor::Black, Amount::Fixed(3)),
            ),
        ])),
        Ability::activated(Cost::loyalty(-5)).effect(&create_tokens(you(), &LORD_OF_THE_PIT, 1)),
        Ability::commander_keyword(CommanderKeyword::CanBeYourCommander),
    ])
    .card()
    .creating(&[&ZOMBIE, &LORD_OF_THE_PIT]);
