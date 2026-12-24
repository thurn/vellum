// Generated from the card store by `just card header`: notes go below the end marker.
//! Riverchurn Monument {1}{U}
//! Artifact
//!
//! {1}, {T}: Any number of target players each mill two cards. (Each of them puts the top two cards
//! of their library into their graveyard.)
//! Exhaust — {2}{U}{U}, {T}: Any number of target players each mill cards equal to the number of
//! cards in their graveyard. (Activate each exhaust ability only once.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::RiverchurnMonument
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::player().range(0, u8::MAX))
            .effect(&for_each_player(
                Players::Target(SpecIx::new(0)),
                &Effect::Mill {
                    player: that_player(),
                    count: Amount::Fixed(2),
                },
            )),
        Ability::activated(Cost::of(mana("{2}{U}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::player().range(0, u8::MAX))
            .effect(&for_each_player(
                Players::Target(SpecIx::new(0)),
                &Effect::Mill {
                    player: that_player(),
                    count: Amount::Count(&graveyard_of(&Players::ThatPlayer)),
                },
            ))
            .exhaust(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
