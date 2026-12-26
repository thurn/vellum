// Generated from the card store by `just card header`: notes go below the end marker.
//! Dina, Soul Steeper {B}{G}
//! Legendary Creature — Dryad Druid, 1/3
//!
//! Whenever you gain life, each opponent loses 1 life.
//! {1}, Sacrifice another creature: Dina gets +X/+0 until end of turn, where X is the sacrificed
//! creature's power.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DinaSoulSteeper
    .abilities(&[
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&lose_life(each_opponent(), 1)),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::sacrifice_another(Filter::Types(Types::CREATURE))],
        ))
        .where_x()
        .effect(&modify(
            this(),
            &[Modification::plus_pt_by(
                &Amount::Power(Objects::Paid(CostAction::Sacrifice)),
                &Amount::Fixed(0),
            )],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Dina gets the power of the creature sacrificed")
                .battlefield(P0, &[Card::DinaSoulSteeper, Prop::Vanilla, Card::Swamp])
                .actions(&[
                    ME.activates(Card::DinaSoulSteeper, 1),
                    Resolve,
                    ME.pt(Card::DinaSoulSteeper, 3, 3),
                ]),
        ];
}
