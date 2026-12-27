// Generated from the card store by `just card header`: notes go below the end marker.
//! Demonic Rising {3}{B}{B}
//! Enchantment
//!
//! At the beginning of your end step, if you control exactly one creature, create a 5/5 black Demon
//! creature token with flying.
// End of the generated card header.
// Provisional (unread 6f317138f349, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Demonic Rising
static DEMON: CardDef = Token::DemonToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::DemonicRising
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::Equal,
                Amount::Fixed(1),
            ))
            .effect(&create_tokens(you(), &DEMON, 1)),
    ])
    .card()
    .creating(&[&DEMON]);
