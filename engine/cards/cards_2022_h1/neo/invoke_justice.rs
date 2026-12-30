// Generated from the card store by `just card header`: notes go below the end marker.
//! Invoke Justice {1}{W}{W}{W}{W}
//! Sorcery
//!
//! Return target permanent card from your graveyard to the battlefield, then distribute four +1/+1
//! counters among any number of creatures and/or Vehicles target player controls.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURES_AND_VEHICLES: Filter =
    Filter::AnyOf(&[creature(), Filter::Subtype(Subtype::Vehicle)]);

pub static CARD: CardDef = Printed::InvokeJustice
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::graveyard_card(Filter::All(&[Filter::Types(Types::PERMANENT), yours()])),
            TargetSpec::player(),
        ])
        .effect(&sequence(&[
            put_onto_battlefield(&const { onto_battlefield(target()) }),
            distribute_among(
                permanents_controlled_by(&nth_target_player(1), CREATURES_AND_VEHICLES),
                CounterKind::PlusOne,
                4,
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const JUSTICE: &str = Card::InvokeJustice;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("The returned creature may take all four counters")
                .hand(P0, &[JUSTICE])
                .battlefield(
                    P0,
                    &[
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                    ],
                )
                .graveyard(P0, &[Prop::GreenCreature])
                .actions(&[
                    ME.casts(JUSTICE),
                    ME.targets_player(ME),
                    Resolve,
                    ME.yes(),
                    ME.controls(Prop::GreenCreature, 1),
                    ME.counters(Prop::GreenCreature, CounterKind::PlusOne, 4),
                ]),
        ];
}
