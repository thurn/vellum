// Generated from the card store by `just card header`: notes go below the end marker.
//! Hivis of the Scale {3}{R}{R}
//! Legendary Creature — Lizard Shaman, 3/4
//!
//! You may choose not to untap Hivis during your untap step.
//! {T}: Gain control of target Dragon for as long as you control Hivis and Hivis remains tapped.
// End of the generated card header.
// Provisional (unread 0ee7829ee6b7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HivisOfTheScale
    .abilities(&[
        Ability::rule_change(&MAY_STAY_TAPPED),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Dragon),
            ))
            .effect(&modify(
                target(),
                &[Modification::Control],
                Duration::WhileSource(SourceBound::YOU_CONTROL_TAPPED),
            )),
    ])
    .card();
