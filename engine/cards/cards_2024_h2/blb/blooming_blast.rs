// Generated from the card store by `just card header`: notes go below the end marker.
//! Blooming Blast {1}{R}
//! Instant
//!
//! Gift a Treasure (You may promise an opponent a gift as you cast this spell. If you do, they
//! create a Treasure token before its other effects. It's an artifact with "{T}, Sacrifice this
//! token: Add one mana of any color.")
//! Blooming Blast deals 2 damage to target creature. If the gift was promised, Blooming Blast also
//! deals 3 damage to that creature's controller.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{GIFT_A_TREASURE, TREASURE};

pub static CARD: CardDef = Printed::BloomingBlast
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::gift_promised(&GIFT_A_TREASURE),
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(2),
            },
            if_then(
                Condition::Paid(CastingKind::Gift),
                &Effect::DealDamage {
                    to: Recipients::Players(Players::ControllerOf(target())),
                    amount: Amount::Fixed(3),
                },
            ),
        ]))])
    .casting(&[CastingOption::Gift])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
