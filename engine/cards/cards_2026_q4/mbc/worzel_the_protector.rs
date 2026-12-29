// Generated from the card store by `just card header`: notes go below the end marker.
//! Worzel, the Protector {1}{W}{W}{W}
//! Legendary Planeswalker — Worzel, loyalty 4
//!
//! 0: Create a 1/1 white Cat creature token with "{T}: Put a loyalty counter on each planeswalker
//! you control."
//! −1: Look at the top six cards of your library. You may reveal a planeswalker or basic Plains
//! card from among them and put it into your hand. Put the rest on the bottom of your library in a
//! random order.
//! −8: Create ten Scryb Sprites tokens. (They're {G} 1/1 Faerie creatures with flying.)
//! Worzel, the Protector can be your commander.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CAT: CardDef = unprinted_token(
    "Cat Token",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Cat]),
    Colors::WHITE,
    Some((1, 1)),
)
.abilities(&[Ability::activated(Cost::TAP).effect(&add_counters(
    permanents(Filter::All(&[
        Filter::Types(Types::PLANESWALKER),
        Filter::Whose(&Players::You),
    ])),
    CounterKind::Loyalty,
    1,
))])
.card();

static SCRYB_SPRITES: CardDef = unprinted_token_with_cost(
    "Scryb Sprites",
    mana("{G}"),
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Faerie]),
    Colors::GREEN,
    Some((1, 1)),
)
.keywords(Keywords::FLYING)
.named_only()
.card();

pub static CARD: CardDef = Printed::WorzelTheProtector
    .abilities(&[
        Ability::activated(Cost::loyalty(0)).effect(&create_tokens(you(), &CAT, 1)),
        Ability::activated(Cost::loyalty(-1)).effect(&dig(
            you(),
            6,
            Taken::Choose(&may_reveal_into_hand(Filter::AnyOf(&[
                Filter::Types(Types::PLANESWALKER),
                Filter::All(&[
                    Filter::Subtype(Subtype::Plains),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
            ]))),
            LibraryOrder::Random,
        )),
        Ability::activated(Cost::loyalty(-8)).effect(&create_tokens(you(), &SCRYB_SPRITES, 10)),
        Ability::commander_keyword(CommanderKeyword::CanBeYourCommander),
    ])
    .card()
    .creating(&[&CAT, &SCRYB_SPRITES]);
