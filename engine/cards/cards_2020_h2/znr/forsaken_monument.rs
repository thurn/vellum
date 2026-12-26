// Generated from the card store by `just card header`: notes go below the end marker.
//! Forsaken Monument {5}
//! Legendary Artifact
//!
//! Colorless creatures you control get +2/+2.
//! Whenever you tap a permanent for {C}, add an additional {C}.
//! Whenever you cast a colorless spell, you gain 2 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForsakenMonument
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Colorless,
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::mana_change(&ManaChange::Adds {
            tapped: Tapped::Your(Filter::Any),
            added: Added::Of(ManaSet::one(ManaColor::Colorless)),
            produced: Some(ManaColor::Colorless),
        }),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colorless))
            .effect(&gain_life(you(), 2)),
    ])
    .card();
