// Generated from the card store by `just card header`: notes go below the end marker.
//! Colossus of the Blood Age {4}{R}{W}
//! Artifact Creature — Construct, 6/6
//!
//! When this creature enters, it deals 3 damage to each opponent and you gain 3 life.
//! When this creature dies, discard any number of cards, then draw that many cards plus one.
// End of the generated card header.
// Provisional (unread d95dcf6d954d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ColossusOfTheBloodAge
    .abilities(&[
        when_enters(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(3),
            },
            gain_life(you(), 3),
        ])),
        Ability::triggered(&Trigger::DIES).effect(&sequence(&[
            discard_up_to(you(), 255),
            Effect::Draw {
                player: you(),
                count: Amount::Plus(1, &Amount::ThatMany),
            },
        ])),
    ])
    .wordings(&[
        Wording::of(0)
            .joined(&[Join::And])
            .refers(&[(1, Reference::It)]),
        Wording::of(1).joined(&[Join::Then]),
    ])
    .card();
