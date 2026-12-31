// Generated from the card store by `just card header`: notes go below the end marker.
//! Worship {3}{W}
//! Enchantment
//!
//! If you control a creature, damage that would reduce your life total to less than 1 reduces it to
//! 1 instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Worship
    .abilities(&[
        Ability::replacing(&Replacement::damage_life_floor(1)).only_if(&Condition::Compare(
            Amount::Count(&permanents(creature_you_control())),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Worship leaves a player with a creature at 1 life")
                .interaction(&[Card::VolcanicHammer, Card::EliteVanguard])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &[Card::Mountain, Card::Mountain])
                .hand(P0, &[Card::VolcanicHammer])
                .library(P0, &[Card::Island; 20])
                .life(P1, 2)
                .battlefield(P1, &[Card::Worship, Card::EliteVanguard])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::cast(P0, Card::VolcanicHammer),
                    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 1,
                    }),
                ]),
        ];
}
