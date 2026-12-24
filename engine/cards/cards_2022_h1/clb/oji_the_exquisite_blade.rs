// Generated from the card store by `just card header`: notes go below the end marker.
//! Oji, the Exquisite Blade {2}{W}{U}
//! Legendary Creature — Human Monk, 2/3
//!
//! When Oji enters, you gain 2 life and scry 2.
//! Whenever you cast your second spell each turn, exile up to one target creature you control, then
//! return it to the battlefield under its owner's control.
// End of the generated card header.
// Provisional (unread ad57f1e6d418, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OjiTheExquisiteBlade
    .abilities(&[
        when_enters(&sequence(&[gain_life(you(), 2), scry(you(), 2)])),
        Ability::triggered(
            &Trigger::casts(Players::You, Filter::Any).numbered(CastNumber::ByCaster(2)),
        )
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            exile(target()),
            put_onto_battlefield(&onto_battlefield(those())),
        ])),
    ])
    .card();
