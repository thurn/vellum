// Generated from the card store by `just card header`: notes go below the end marker.
//! Atarka Pummeler {4}{R}
//! Creature — Ogre Warrior, 4/5
//!
//! Formidable — {3}{R}{R}: Creatures you control gain menace until end of turn. Activate only if
//! creatures you control have total power 8 or greater. (They can't be blocked except by two or
//! more creatures.)
// End of the generated card header.
// Provisional (unread a85c48ea4d5d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AtarkaPummeler
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{R}{R}")))
        .only_if(&Condition::Compare(
            Amount::Power(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(8),
        ))
        .effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::AddKeywords(Keywords::MENACE)],
            Duration::EndOfTurn,
        ))])
    .flavor_words(&[FlavorWord::new(0, "Formidable")])
    .card();
