// Generated from the card store by `just card header`: notes go below the end marker.
//! Wayfaring Temple {1}{G}{W}
//! Creature — Elemental, */*
//!
//! Wayfaring Temple's power and toughness are each equal to the number of creatures you control.
//! Whenever this creature deals combat damage to a player, populate. (Create a token that's a copy
//! of a creature token you control.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WayfaringTemple
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
            )],
        }),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&populate()),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD_NAME: &str = Card::WayfaringTemple;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Wayfaring Temple populates when it deals combat damage to a player")
                .hand(P0, &[Card::CallOfTheConclave])
                .battlefield(P0, &[CARD_NAME, Card::Forest, Card::Plains])
                .interaction(&[Card::CallOfTheConclave])
                .actions(&[
                    ME.casts(Card::CallOfTheConclave),
                    Resolve,
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(CARD_NAME),
                    advance_to(1, TurnStep::EndOfCombat),
                    THEM.life(18),
                    ME.controls("Centaur Token", 2),
                ]),
        ];
}
