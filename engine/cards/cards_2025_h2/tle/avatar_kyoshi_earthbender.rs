// Generated from the card store by `just card header`: notes go below the end marker.
//! Avatar Kyoshi, Earthbender {5}{G}{G}{G}
//! Legendary Creature — Human Avatar, 6/6
//!
//! During your turn, Avatar Kyoshi has hexproof.
//! At the beginning of combat on your turn, earthbend 8, then untap that land. (Target land you
//! control becomes a 0/0 creature with haste that's still a land. Put eight +1/+1 counters on it.
//! When it dies or is exiled, return it to the battlefield tapped.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvatarKyoshiEarthbender
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&earthbend_target())
            .effect(&sequence(&[
                earthbend(target(), Amount::Fixed(8)),
                Effect::Untap(target()),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
