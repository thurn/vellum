// Generated from the card store by `just card header`: notes go below the end marker.
//! Metalworker {3}
//! Artifact Creature — Construct, 1/2
//!
//! {T}: Reveal any number of artifact cards in your hand. Add {C}{C} for each card revealed this
//! way.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Metalworker
    .abilities(&[Ability::mana_of(
        Cost::of_parts(&[
            CostPart::TAP,
            CostPart::reveal_any_number(Filter::Types(Types::ARTIFACT)),
        ]),
        &[Term::counted(
            ManaColor::Colorless,
            Amount::Times(2, &Amount::Count(&Objects::Paid(CostAction::Reveal))),
        )],
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const METALWORKER: &str = Card::Metalworker;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("two revealed artifact cards add four colorless mana")
                .battlefield(P0, &[METALWORKER])
                .hand(P0, &[Prop::Artifact, Prop::ColorlessCreature])
                .actions(&[
                    ME.activates(METALWORKER, 0),
                    ME.picks_up_to(Prop::Artifact),
                    ME.picks_up_to(Prop::ColorlessCreature),
                    ME.mana(ManaColor::Colorless, 4),
                ]),
        ];
}
