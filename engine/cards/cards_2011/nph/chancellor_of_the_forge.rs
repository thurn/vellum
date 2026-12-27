// Generated from the card store by `just card header`: notes go below the end marker.
//! Chancellor of the Forge {4}{R}{R}{R}
//! Creature — Phyrexian Giant, 5/5
//!
//! You may reveal this card from your opening hand. If you do, at the beginning of the first
//! upkeep, create a 1/1 red Phyrexian Goblin creature token with haste.
//! When this creature enters, create X 1/1 red Phyrexian Goblin creature tokens with haste, where X
//! is the number of creatures you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Chancellor of the Forge
static PHYREXIAN_GOBLIN: CardDef = Token::PhyrexianGoblinToken.keywords(Keywords::HASTE).card();

static FIRST_UPKEEP: Trigger = Trigger::step(TurnStep::Upkeep, Players::EachPlayer).next();

pub static CARD: CardDef = Printed::ChancellorOfTheForge
    .abilities(&[
        Ability::opening_hand(&OpeningHand {
            only_if: None,
            action: &sequence(&[reveal(this()), delay(1)]),
        }),
        Ability::triggered(&FIRST_UPKEEP).effect(&create_tokens(you(), &PHYREXIAN_GOBLIN, 1)),
        Ability::triggered(&Trigger::ENTERS)
            .where_x()
            .effect(&create_tokens_arriving(
                you(),
                &PHYREXIAN_GOBLIN,
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
                Arrival::NONE,
            )),
    ])
    .card()
    .creating(&[&PHYREXIAN_GOBLIN]);
