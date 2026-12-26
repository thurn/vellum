// Generated from the card store by `just card header`: notes go below the end marker.
//! Siren Stormtamer {U}
//! Creature — Siren Pirate Wizard, 1/1
//!
//! Flying
//! {U}, Sacrifice this creature: Counter target spell or ability that targets you or a creature you
//! control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SirenStormtamer
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::SpellOrAbility,
                Filter::Targets {
                    what: &Recipients::Both(
                        Players::You,
                        Objects::All {
                            zone: Zone::Battlefield,
                            filter: Filter::All(&[creature(), yours()]),
                        },
                    ),
                    only: false,
                },
            ))
            .effect(&counter(target())),
    ])
    .card();
