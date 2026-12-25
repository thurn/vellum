// Generated from the card store by `just card header`: notes go below the end marker.
//! Teysa, Orzhov Scion {1}{W}{B}
//! Legendary Creature — Human Advisor, 2/3
//!
//! Sacrifice three white creatures: Exile target creature.
//! Whenever another black creature you control dies, create a 1/1 white Spirit creature token with
//! flying.
// End of the generated card header.
// Provisional (unread f7a6d415e482, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Teysa, Orzhov Scion
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Colors(Colors::BLACK),
    ])),
);
static SPIRIT: CardDef = Token::SpiritToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::TeysaOrzhovScion
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice_n(
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(Colors::WHITE),
            ]),
            3,
        )]))
        .target(&TargetSpec::creature())
        .effect(&exile(target())),
        Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &SPIRIT, 1)),
    ])
    .card()
    .creating(&[&SPIRIT]);
