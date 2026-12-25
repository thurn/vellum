// Generated from the card store by `just card header`: notes go below the end marker.
//! K't'inga-Class Battle Cruiser {3}
//! Artifact — Spacecraft, 5/5
//!
//! Whenever this Spacecraft enters or attacks, one or two target Klingons and/or Warriors you
//! control gain flying until end of turn.
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Spacecraft. Station only as a sorcery. It's an artifact creature at 4+.)
//! 4+ | Flying
// End of the generated card header.
// Provisional (unread 739cfb3d10ae, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = modify(
    target(),
    &[Modification::AddKeywords(Keywords::FLYING)],
    Duration::EndOfTurn,
);

pub static CARD: CardDef = Printed::KtingaClassBattleCruiser
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::AnyOf(&[
                        Filter::All(&[
                            Filter::Subtype(Subtype::Klingon),
                            Filter::Whose(&Players::You),
                        ]),
                        Filter::All(&[
                            Filter::Subtype(Subtype::Warrior),
                            Filter::Whose(&Players::You),
                        ]),
                    ]),
                )
                .range(1, 2),
            )
            .effect(&PAIRED_EFFECT_0),
        Ability::triggered(&Trigger::ATTACKS)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::AnyOf(&[
                        Filter::All(&[
                            Filter::Subtype(Subtype::Klingon),
                            Filter::Whose(&Players::You),
                        ]),
                        Filter::All(&[
                            Filter::Subtype(Subtype::Warrior),
                            Filter::Whose(&Players::You),
                        ]),
                    ]),
                )
                .range(1, 2),
            )
            .effect(&PAIRED_EFFECT_0)
            .in_paragraph_before(),
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<4>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(5)),
            Modification::AddKeywords(Keywords::FLYING),
        ])),
    ])
    .card();
