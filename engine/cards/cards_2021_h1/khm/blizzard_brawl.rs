// Generated from the card store by `just card header`: notes go below the end marker.
//! Blizzard Brawl {G}
//! Snow Sorcery
//!
//! Choose target creature you control and target creature you don't control. If you control three
//! or more snow permanents, the creature you control gets +1/+0 and gains indestructible until end
//! of turn. Then those creatures fight each other. (Each deals damage equal to its power to the
//! other.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SNOW_PERMANENTS: Objects = permanents(Filter::All(&[
    Filter::Supertypes(Supertypes::SNOW),
    Filter::Whose(&Players::You),
]));

pub static CARD: CardDef = Printed::BlizzardBrawl
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(TargetKind::Permanent, creature_you_control()),
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Whose(&Players::You)),
                ]),
            ),
        ])
        .effect(&sequence(&[
            if_then(
                Condition::Compare(
                    Amount::Count(&SNOW_PERMANENTS),
                    Comparison::AtLeast,
                    Amount::Fixed(3),
                ),
                &modify(
                    target(),
                    &[
                        Modification::ModifyPt(1, 0),
                        Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
                    ],
                    Duration::EndOfTurn,
                ),
            ),
            fight(target(), nth_target(1)),
        ]))])
    .card();
