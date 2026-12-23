// Generated from the card store by `just card header`: notes go below the end marker.
//! Alpharael, Stonechosen {3}{B}{B}
//! Legendary Creature — Human Cleric, 3/3
//!
//! Ward—Discard a card at random.
//! Void — Whenever Alpharael attacks, if a nonland permanent left the battlefield this turn or a
//! spell was warped this turn, defending player loses half their life, rounded up.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlpharaelStonechosen
    .abilities(&[
        Ability::ward(Cost::of_parts(&[CostPart::discard_at_random(1)])),
        Ability::triggered(&Trigger::ATTACKS)
            .only_if(&Condition::VOID)
            .effect(&Effect::LoseLife {
                player: Players::DefendingPlayer,
                amount: Amount::Half {
                    of: &Amount::Life(Players::DefendingPlayer),
                    round_up: true,
                },
            }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
