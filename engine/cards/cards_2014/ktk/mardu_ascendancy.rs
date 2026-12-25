// Generated from the card store by `just card header`: notes go below the end marker.
//! Mardu Ascendancy {R}{W}{B}
//! Enchantment
//!
//! Whenever a nontoken creature you control attacks, create a 1/1 red Goblin creature token that's
//! tapped and attacking.
//! Sacrifice this enchantment: Creatures you control get +0/+3 until end of turn.
// End of the generated card header.
// Provisional (unread fe37f8240b08, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Mardu Ascendancy
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);
static GOBLIN: CardDef = Token::GoblinToken.card();

pub static CARD: CardDef = Printed::MarduAscendancy
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&create_attacking_tokens(
            you(),
            &GOBLIN,
            1,
            each_opponent(),
        )),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(0, 3)],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&GOBLIN]);
