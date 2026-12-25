// Generated from the card store by `just card header`: notes go below the end marker.
//! Ring of Immortals {5}
//! Artifact
//!
//! {3}, {T}: Counter target instant or Aura spell that targets a permanent you control.
// End of the generated card header.
// Provisional (unread 33ecd6de7771, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RingOfImmortals
    .abilities(
        &[Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Spell,
                Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::Types(Types::INSTANT),
                        Filter::Subtype(Subtype::Aura),
                    ]),
                    Filter::Targets {
                        what: &Recipients::Permanents(Objects::All {
                            zone: Zone::Battlefield,
                            filter: Filter::Whose(&Players::You),
                        }),
                        only: false,
                    },
                ]),
            ))
            .effect(&counter(target()))],
    )
    .card();
