// Generated from the card store by `just card header`: notes go below the end marker.
//! Radha, Coalition Warlord {2}{R}{G}
//! Legendary Creature — Elf Warrior, 3/3
//!
//! Domain — Whenever Radha becomes tapped, another target creature you control gets +X/+X until end
//! of turn, where X is the number of basic land types among lands you control.
// End of the generated card header.
// Provisional (unread 852a0a1c2659, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RadhaCoalitionWarlord
    .abilities(&[Ability::triggered(&Trigger::BECOMES_TAPPED)
        .domain()
        .where_x()
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )
            .other(),
        )
        .effect(&modify(
            target(),
            &[Modification::plus_pt_by(
                &Amount::Distinct(
                    Quality::BasicLandType,
                    &permanents(Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Whose(&Players::You),
                    ])),
                ),
                &Amount::Distinct(
                    Quality::BasicLandType,
                    &permanents(Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Whose(&Players::You),
                    ])),
                ),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
