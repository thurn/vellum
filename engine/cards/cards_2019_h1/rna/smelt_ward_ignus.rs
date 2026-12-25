// Generated from the card store by `just card header`: notes go below the end marker.
//! Smelt-Ward Ignus {1}{R}
//! Creature — Elemental, 2/1
//!
//! {2}{R}, Sacrifice this creature: Gain control of target creature with power 3 or less until end
//! of turn. Untap that creature. It gains haste until end of turn. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 5432c33e4aa6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SmeltWardIgnus
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{R}"), &[CostPart::SACRIFICE]))
            .as_a_sorcery()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), power_at_most(3)]),
            ))
            .effect(&sequence(&[
                modify(target(), &[Modification::Control], Duration::EndOfTurn),
                Effect::Untap(target()),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .card();
