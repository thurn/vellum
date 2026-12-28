// Generated from the card store by `just card header`: notes go below the end marker.
//! Colossal Plow {2}
//! Artifact — Vehicle, 6/3
//!
//! Whenever this Vehicle attacks, add {W}{W}{W} and you gain 3 life. Until end of turn, you don't
//! lose this mana as steps and phases end.
//! Crew 6 (Tap any number of creatures you control with total power 6 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ColossalPlow
    .abilities(&[
        whenever_attacks(&sequence(&[
            Effect::Mana(ManaGain::Kept {
                player: Players::You,
                color: ManaColor::White,
                amount: Amount::Fixed(3),
                until: Duration::EndOfTurn,
            }),
            gain_life(you(), 3),
        ])),
        Ability::crew(6),
    ])
    .card();
