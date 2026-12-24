// Generated from the card store by `just card header`: notes go below the end marker.
//! Hauntwoods Shrieker {1}{G}{G}
//! Creature — Beast Mutant, 3/3
//!
//! Whenever this creature attacks, manifest dread. (Look at the top two cards of your library. Put
//! one onto the battlefield face down as a 2/2 creature and the other into your graveyard. Turn it
//! face up any time for its mana cost if it's a creature card.)
//! {1}{G}: Reveal target face-down permanent. If it's a creature card, you may turn it face up.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HauntwoodsShrieker
    .abilities(&[
        whenever_attacks(&manifest_dread(you())),
        Ability::activated(Cost::mana(mana("{1}{G}")))
            .target(&TargetSpec::permanent(Filter::FaceDown))
            .effect(&sequence(&[
                reveal(target()),
                if_then(
                    Condition::CardIs(target(), creature()),
                    &may(you(), &turn_face_up(target())),
                ),
            ])),
    ])
    .card();
