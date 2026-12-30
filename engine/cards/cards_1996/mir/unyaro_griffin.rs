// Generated from the card store by `just card header`: notes go below the end marker.
//! Unyaro Griffin {3}{W}
//! Creature — Griffin, 2/2
//!
//! Flying
//! Sacrifice this creature: Counter target red instant or sorcery spell.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnyaroGriffin
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::part(&CostPart::SACRIFICE))
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Types(Types::INSTANT),
                    Filter::Types(Types::SORCERY),
                ]),
                Filter::Colors(Colors::RED),
            ]),
        ))
        .effect(&counter(target()))])
    .card();