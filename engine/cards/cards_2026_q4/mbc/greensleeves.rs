// Generated from the card store by `just card header`: notes go below the end marker.
//! Greensleeves {4}{G}{G}
//! Legendary Planeswalker — Greensleeves, loyalty 5
//!
//! +2: Create a Giant Badger token. (It's a {1}{G}{G} 2/2 Badger creature with "Whenever this token
//! blocks, it gets +2/+2 until end of turn.")
//! −3: Mill three cards. Put all permanent cards from among them into your hand.
//! −8: Until end of turn, creatures you control have base power and toughness 8/8 and gain trample.
//! Greensleeves can be your commander.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static GIANT_BADGER: CardDef = unprinted_token_with_cost(
    "Giant Badger",
    mana("{1}{G}{G}"),
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Badger]),
    Colors::GREEN,
    Some((2, 2)),
)
.abilities(&[Ability::triggered(&Trigger::BLOCKS).effect(&modify(
    this(),
    &[Modification::ModifyPt(2, 2)],
    Duration::EndOfTurn,
))])
.named_only()
.card();

pub static CARD: CardDef = Printed::Greensleeves
    .abilities(&[
        Ability::activated(Cost::loyalty(2)).effect(&create_tokens(you(), &GIANT_BADGER, 1)),
        Ability::activated(Cost::loyalty(-3)).effect(&sequence(&[
            mill(you(), 3),
            return_to_hand(Objects::Matching(&those(), Filter::Types(Types::PERMANENT))),
        ])),
        Ability::activated(Cost::loyalty(-8)).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[
                Modification::SetBasePt(&Amount::Fixed(8), &Amount::Fixed(8)),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        )),
        Ability::commander_keyword(CommanderKeyword::CanBeYourCommander),
    ])
    .card()
    .creating(&[&GIANT_BADGER]);
