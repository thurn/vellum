// Generated from the card store by `just card header`: notes go below the end marker.
//! Atarka Beastbreaker {1}{G}
//! Creature — Human Warrior, 2/2
//!
//! Formidable — {4}{G}: This creature gets +4/+4 until end of turn. Activate only if creatures you
//! control have total power 8 or greater.
// End of the generated card header.
// Provisional (unread 4536b9ccb332, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AtarkaBeastbreaker
    .abilities(&[Ability::activated(Cost::mana(mana("{4}{G}")))
        .only_if(&Condition::Compare(
            Amount::Power(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(8),
        ))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(4, 4)],
            Duration::EndOfTurn,
        ))])
    .flavor_words(&[FlavorWord::new(0, "Formidable")])
    .card();
