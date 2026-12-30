// Generated from the card store by `just card header`: notes go below the end marker.
//! Max, the Daredevil {1}{R}{G}
//! Legendary Creature — Human, 3/2
//!
//! Haste
//! Whenever you cast your second spell each turn, untap target creature, then investigate. (Create
//! a colorless Clue artifact token with "{2}, Sacrifice this artifact: Draw a card.")
//! Partner—Friends forever (You can have two commanders if both have this ability.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MaxTheDaredevil
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::casts(you(), Filter::Any).numbered(CastNumber::ByCaster(2)))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                Effect::Untap(target()),
                crate::tokens::investigate(),
            ])),
        Ability::commander_keyword(CommanderKeyword::PartnerVariant("Friends forever")),
    ])
    .card()
    .creating(&[&crate::tokens::CLUE]);
