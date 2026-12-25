// Generated from the card store by `just card header`: notes go below the end marker.
//! Galadriel of Lothlórien {1}{G}{U}
//! Legendary Creature — Elf Noble, 3/3
//!
//! Whenever the Ring tempts you, if you chose a creature other than Galadriel as your Ring-bearer,
//! scry 3.
//! Whenever you scry, you may reveal the top card of your library. If a land card is revealed this
//! way, put it onto the battlefield tapped.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::GaladrielOfLothlorien
    .abilities(&[
        Ability::triggered(&const { Trigger::ring_tempts(Players::You) })
            .only_if(&Condition::ChoseOtherRingBearer)
            .effect(&scry(you(), 3)),
        Ability::triggered(&Trigger::scries(Players::You)).effect(&sequence(&[
            may(you(), &reveal(top_of_library(&you(), 1))),
            if_then(
                Condition::Is(those(), Filter::Types(Types::LAND)),
                &put_onto_battlefield(&PutOnto {
                    tapped: true,
                    under: Some(Players::You),
                    ..onto_battlefield(those())
                }),
            ),
        ])),
    ])
    .card();
