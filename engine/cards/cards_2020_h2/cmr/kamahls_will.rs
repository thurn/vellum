// Generated from the card store by `just card header`: notes go below the end marker.
//! Kamahl's Will {3}{G}
//! Instant
//!
//! Choose one. If you control a commander as you cast this spell, you may choose both instead.
//! • Until end of turn, any number of target lands you control become 1/1 Elemental creatures with
//! vigilance, indestructible, and haste. They're still lands.
//! • Choose target creature you don't control. Each creature you control deals damage equal to its
//! power to that creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const PACK: Objects = permanents(Filter::All(&[creature(), yours()]));

pub static CARD: CardDef = Printed::KamahlsWill
    .abilities(&[Ability::modal(
        &Modal::choose_one(&[
            Mode::new(
                &modify(
                    target(),
                    &[
                        Modification::AddTypes(Types::CREATURE),
                        Modification::AddSubtype(Subtype::Elemental),
                        Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
                        Modification::AddKeywords(
                            Keywords::VIGILANCE
                                .union(Keywords::INDESTRUCTIBLE)
                                .union(Keywords::HASTE),
                        ),
                    ],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::up_to(
                    u8::MAX,
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::LAND), yours()]),
                )],
            ),
            Mode::new(
                &damage_from(PACK, &Recipients::Permanents(target()), Amount::Power(PACK)),
                &[TargetSpec::permanent(Filter::All(&[
                    creature(),
                    Filter::Not(&yours()),
                ]))],
            ),
        ])
        .with_extra(&ExtraModes {
            condition: exists(&permanents(Filter::All(&[yours(), Filter::Commander]))),
            max: 2,
            optional: true,
        }),
    )])
    .card();
