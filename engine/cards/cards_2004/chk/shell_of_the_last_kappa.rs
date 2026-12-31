// Generated from the card store by `just card header`: notes go below the end marker.
//! Shell of the Last Kappa {3}
//! Legendary Artifact
//!
//! {3}, {T}: Exile target instant or sorcery spell that targets you. (The spell has no effect.)
//! {3}, {T}, Sacrifice Shell of the Last Kappa: You may cast a spell from among cards exiled with
//! Shell of the Last Kappa without paying its mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShellOfTheLastKappa
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Spell,
                Filter::All(&[
                    Filter::Types(Types::INSTANT.union(Types::SORCERY)),
                    Filter::Targets {
                        what: &Recipients::Players(Players::You),
                        only: false,
                    },
                ]),
            ))
            .effect(&exile_linked(target())),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&may_cast_on(you(), exiled_with_this(), &CastTerms::FREE)),
    ])
    .card();
