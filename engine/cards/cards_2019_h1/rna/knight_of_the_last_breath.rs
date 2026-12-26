// Generated from the card store by `just card header`: notes go below the end marker.
//! Knight of the Last Breath {5}{W}{B}
//! Creature — Giant Knight, 4/4
//!
//! {3}, Sacrifice another nontoken creature: Create a 1/1 white and black Spirit creature token
//! with flying.
//! Afterlife 3 (When this creature dies, create three 1/1 white and black Spirit creature tokens
//! with flying.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Knight of the Last Breath
static SPIRIT: CardDef = Token::SpiritTokenWb.keywords(Keywords::FLYING).card();
static SPIRITS: Effect = create_tokens(you(), &SPIRIT, 3);

pub static CARD: CardDef = Printed::KnightOfTheLastBreath
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{3}"),
            &[CostPart::sacrifice_another(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Token),
            ]))],
        ))
        .effect(&create_tokens(you(), &SPIRIT, 1)),
        Ability::afterlife(&SPIRITS),
    ])
    .card()
    .creating(&[&SPIRIT]);
