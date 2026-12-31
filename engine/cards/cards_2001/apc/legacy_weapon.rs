// Generated from the card store by `just card header`: notes go below the end marker.
//! Legacy Weapon {7}
//! Legendary Artifact
//!
//! {W}{U}{B}{R}{G}: Exile target permanent.
//! If Legacy Weapon would be put into a graveyard from anywhere, reveal Legacy Weapon and shuffle
//! it into its owner's library instead.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LegacyWeapon
    .abilities(&[
        Ability::activated(Cost::mana(mana("{W}{U}{B}{R}{G}")))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&exile(target())),
        Ability::replacing(&Replacement::this_shuffled_instead(Zone::Graveyard)).everywhere(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A countered Legacy Weapon is shuffled into its owner's library instead")
                .interaction(&[Card::ManaDrain])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &[
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                    ],
                )
                .hand(P0, &[Card::LegacyWeapon])
                .library(P0, &[Card::Island; 20])
                .battlefield(P1, &[Card::Island, Card::Island])
                .hand(P1, &[Card::ManaDrain, Card::LegacyWeapon])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::cast(P0, Card::LegacyWeapon),
                    Action::cast(P1, Card::ManaDrain),
                    Action::cast(P1, Card::LegacyWeapon),
                    Action::answer(P1, DecisionKind::PaymentPlan, Pick::Plan { i: 0 }),
                    Action::pass(P1),
                    Action::AdvanceTo {
                        turn: 2,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 20,
                    }),
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 20,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Hand,
                        card: Some(Card::LegacyWeapon),
                        count: 0,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::LegacyWeapon,
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some(Card::LegacyWeapon),
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Graveyard,
                        card: Some(Card::ManaDrain),
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: Card::LegacyWeapon,
                        count: 1,
                    }),
                ]),
        ];
}
