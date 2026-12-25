// Generated from the card store by `just card header`: notes go below the end marker.
//! Dowsing Device {1}{R}
//! Artifact
//!
//! Whenever this artifact or another artifact you control enters, up to one target creature you
//! control gets +1/+0 and gains haste until end of turn. Then transform this artifact if you
//! control four or more artifacts.
//!
//! Geode Grotto
//! Land — Cave
//!
//! (Transforms from Dowsing Device.)
//! {T}: Add {R}.
//! {2}{R}, {T}: Until end of turn, target creature gains haste and gets +X/+0, where X is the
//! number of artifacts you control. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = card_with_shape(
    Card::DowsingDevice,
    PrintedShape::DowsingDevice,
    &[
        Printed::DowsingDevice.abilities(&[Ability::triggered(&TRIGGER_0)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[
                        Modification::ModifyPt(1, 0),
                        Modification::AddKeywords(Keywords::HASTE),
                    ],
                    Duration::EndOfTurn,
                ),
                if_then(
                    Condition::Compare(
                        Amount::Count(&permanents(Filter::All(&[
                            Filter::Types(Types::ARTIFACT),
                            Filter::Whose(&Players::You),
                            Filter::InZone(Zone::Battlefield),
                        ]))),
                        Comparison::AtLeast,
                        Amount::Fixed(4),
                    ),
                    &transform(this()),
                ),
            ]))]),
        Printed::GeodeGrotto.abilities(&[
            Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
            Ability::activated(Cost::of(mana("{2}{R}"), &[CostPart::TAP]))
                .as_a_sorcery()
                .target(&TargetSpec::creature())
                .effect(&modify(
                    target(),
                    &[
                        Modification::pt_by(
                            &Amount::Count(&permanents(Filter::All(&[
                                Filter::Types(Types::ARTIFACT),
                                Filter::Whose(&Players::You),
                            ]))),
                            &Amount::Fixed(0),
                            PtSigns::Plus,
                        ),
                        Modification::AddKeywords(Keywords::HASTE),
                    ],
                    Duration::EndOfTurn,
                )),
        ]),
    ],
);
