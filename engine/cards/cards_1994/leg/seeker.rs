// Generated from the card store by `just card header`: notes go below the end marker.
//! Seeker {2}{W}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can't be blocked except by artifact creatures and/or white creatures.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Seeker
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&blocked_by(
            Objects::AttachedTo,
            BlockedBy::OnlyMatching(&Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                ]),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Colors(Colors::WHITE),
                ]),
            ])),
        )),
    ])
    .card();
