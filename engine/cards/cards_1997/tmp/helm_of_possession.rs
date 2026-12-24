// Generated from the card store by `just card header`: notes go below the end marker.
//! Helm of Possession {4}
//! Artifact
//!
//! You may choose not to untap this artifact during your untap step.
//! {2}, {T}, Sacrifice a creature: Gain control of target creature for as long as you control this
//! artifact and this artifact remains tapped.
// End of the generated card header.
// Provisional (unread af7e3d452a47, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HelmOfPossession
    .abilities(&[
        Ability::rule_change(&MAY_STAY_TAPPED),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice(Filter::Types(Types::CREATURE)),
            ],
        ))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::Control],
            Duration::WhileSource(SourceBound::YOU_CONTROL_TAPPED),
        )),
    ])
    .card();
