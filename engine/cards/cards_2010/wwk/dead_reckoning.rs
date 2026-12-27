// Generated from the card store by `just card header`: notes go below the end marker.
//! Dead Reckoning {1}{B}{B}
//! Sorcery
//!
//! You may put target creature card from your graveyard on top of your library. If you do, Dead
//! Reckoning deals damage equal to that card's power to target creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeadReckoning
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::graveyard_card(Filter::All(&[creature(), yours()])),
            TargetSpec::creature(),
        ])
        .effect(&sequence(&[
            may(you(), &put_into_library(target(), LibraryPosition::Top)),
            if_then(
                Condition::Did,
                &Effect::DealDamage {
                    to: Recipients::Permanents(nth_target(1)),
                    amount: Amount::Power(target()),
                },
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RECKONING: &str = Card::DeadReckoning;
    const GOYF: &str = Card::Tarmogoyf;
    const GIANT: &str = Card::HillGiant;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("the damage is the power Tarmogoyf had in the graveyard")
                .interaction(&[GOYF])
                .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp])
                .battlefield(P1, &[GIANT])
                .hand(P0, &[RECKONING])
                .graveyard(P0, &[GOYF, Card::Forest, Prop::Instant])
                .actions(&[
                    ME.casts(RECKONING),
                    Resolve,
                    ME.yes(),
                    ME.has(Zone::Library, GOYF, 1),
                    THEM.has(Zone::Graveyard, GIANT, 1),
                ]),
        ];
}
