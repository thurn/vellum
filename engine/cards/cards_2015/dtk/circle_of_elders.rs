// Generated from the card store by `just card header`: notes go below the end marker.
//! Circle of Elders {2}{G}{G}
//! Creature — Human Shaman, 2/4
//!
//! Vigilance
//! Formidable — {T}: Add {C}{C}{C}. Activate only if creatures you control have total power 8 or
//! greater.
// End of the generated card header.
// Provisional (unread 8dd554443619, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CircleOfElders
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::tap_for_mana(ManaSet::of(ManaColor::Colorless, 3)).only_if(&Condition::Compare(
            Amount::Power(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(8),
        )),
    ])
    .flavor_words(&[FlavorWord::new(0, "Formidable")])
    .card();
