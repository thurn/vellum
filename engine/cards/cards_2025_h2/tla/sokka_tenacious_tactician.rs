// Generated from the card store by `just card header`: notes go below the end marker.
//! Sokka, Tenacious Tactician {1}{U}{R}{W}
//! Legendary Creature — Human Warrior Ally, 3/3
//!
//! Menace, prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of
//! turn.)
//! Other Allies you control have menace and prowess.
//! Whenever you cast a noncreature spell, create a 1/1 white Ally creature token.
// End of the generated card header.
// Provisional (proof, oracle-gap, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Sokka, Tenacious Tactician
static ALLY: CardDef = Token::AllyToken.card();

pub static CARD: CardDef =
    Printed::SokkaTenaciousTactician
        .keywords(Keywords::MENACE)
        .abilities(&[
            Ability::prowess(),
            Ability::static_ability(&LayerSpec {
                affected: Objects::Other(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Ally),
                    Filter::Whose(&Players::You),
                ]))),
                condition: None,
                modifications: &[
                    Modification::AddKeywords(Keywords::MENACE),
                    Modification::grant(0),
                ],
            }),
            Ability::triggered(&Trigger::casts(Players::You, noncreature()))
                .effect(&create_tokens(you(), &ALLY, 1)),
        ])
        .grants(&[Ability::prowess()])
        .card()
        .creating(&[&ALLY]);
