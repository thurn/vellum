// Generated from the card store by `just card header`: notes go below the end marker.
//! Necron Monolith {7}
//! Artifact — Vehicle, 7/7
//!
//! Flying, indestructible
//! Eternity Gate — Whenever this Vehicle attacks, mill three cards. For each creature card milled
//! this way, create a 2/2 black Necron Warrior artifact creature token.
//! Crew 4 (Tap any number of creatures you control with total power 4 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Necron Monolith
static NECRON_WARRIOR: CardDef = Token::NecronWarriorToken.card();

pub static CARD: CardDef = Printed::NecronMonolith
    .keywords(Keywords::FLYING.union(Keywords::INDESTRUCTIBLE))
    .abilities(&[
        whenever_attacks(&sequence(&[
            mill(you(), 3),
            create_tokens_arriving(
                you(),
                &NECRON_WARRIOR,
                Amount::Count(&Objects::Matching(
                    &Objects::Those,
                    Filter::Types(Types::CREATURE),
                )),
                Arrival::NONE,
            ),
        ])),
        Ability::crew(4),
    ])
    .flavor_words(&[FlavorWord::new(0, "Eternity Gate")])
    .card()
    .creating(&[&NECRON_WARRIOR]);
