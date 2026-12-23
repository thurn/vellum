// Generated from the card store by `just card header`: notes go below the end marker.
//! Thaumaton Torpedo {1}
//! Artifact
//!
//! {6}, {T}, Sacrifice this artifact: Destroy target nonland permanent. This ability costs {3} less
//! to activate if you attacked with a Spacecraft this turn.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

const REDUCTION: Amount = Amount::If {
    condition: &Condition::AttackedWith(you(), &Filter::Subtype(Subtype::Spacecraft)),
    then: &Amount::Fixed(3),
    otherwise: &Amount::Fixed(0),
};

pub static CARD: CardDef = Printed::ThaumatonTorpedo
    .abilities(&[
        Ability::activated(Cost::of(mana("{6}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::permanent(nonland()))
            .effect(&destroy(target()))
            .costs_less_by(&REDUCTION),
    ])
    .card();
