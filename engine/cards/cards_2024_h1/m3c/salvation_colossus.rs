// Generated from the card store by `just card header`: notes go below the end marker.
//! Salvation Colossus {6}{W}{W}
//! Artifact Creature — Construct, 9/9
//!
//! Flying, vigilance, trample
//! Whenever you attack, other creatures you control get +2/+2 and gain indestructible until end of
//! turn.
//! Unearth—Pay eight {E}. (Pay eight energy counters: Return this card from your graveyard to the
//! battlefield. It gains haste. Exile it at the beginning of the next end step or if it would leave
//! the battlefield. Unearth only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SalvationColossus
    .keywords(
        Keywords::FLYING
            .union(Keywords::TRAMPLE)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[
        Ability::triggered(&Trigger::attack(Players::You)).effect(&modify(
            Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
            ],
            Duration::EndOfTurn,
        )),
        Ability::unearth_cost(
            Cost::part(&CostPart::PayCounters(CounterKind::Energy, 8)),
            2,
        ),
        Ability::unearth_exile(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
