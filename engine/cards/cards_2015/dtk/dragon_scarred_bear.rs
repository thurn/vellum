// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragon-Scarred Bear {2}{G}
//! Creature — Bear, 3/2
//!
//! Formidable — {1}{G}: Regenerate this creature. Activate only if creatures you control have total
//! power 8 or greater.
// End of the generated card header.
// Provisional (unread 44decafc6d76, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragonScarredBear
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{G}")))
        .only_if(&Condition::Compare(
            Amount::Power(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(8),
        ))
        .effect(&regenerate(this()))])
    .flavor_words(&[FlavorWord::new(0, "Formidable")])
    .card();
