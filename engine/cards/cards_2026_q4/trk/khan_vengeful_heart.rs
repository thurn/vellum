// Generated from the card store by `just card header`: notes go below the end marker.
//! Khan, Vengeful Heart {2}{B}{B}
//! Legendary Creature — Human Warrior, 5/3
//!
//! When Khan enters, you may sacrifice another creature or artifact. If you do, draw two cards.
//! You may cast this card from exile.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KhanVengefulHeart
    .abilities(&[when_enters(&sequence(&[
        may(
            you(),
            &sacrifice_another(
                you(),
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::ARTIFACT),
                ]),
            ),
        ),
        if_then(Condition::Did, &draw(you(), 2)),
    ]))])
    .casting(&[CastingOption::FromExile])
    .card();
