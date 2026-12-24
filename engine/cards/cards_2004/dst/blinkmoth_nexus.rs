// Generated from the card store by `just card header`: notes go below the end marker.
//! Blinkmoth Nexus
//! Land
//!
//! {T}: Add {C}.
//! {1}: This land becomes a 1/1 Blinkmoth artifact creature with flying until end of turn. It's
//! still a land.
//! {1}, {T}: Target Blinkmoth creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread e5e552848608, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlinkmothNexus
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::mana(mana("{1}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
                Modification::AddKeywords(Keywords::FLYING),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::SetSubtype(Subtype::Blinkmoth),
            ],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Blinkmoth),
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
