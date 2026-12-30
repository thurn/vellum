// Generated from the card store by `just card header`: notes go below the end marker.
//! Karn, Silver Golem {5}
//! Legendary Artifact Creature — Golem, 4/4
//!
//! Whenever Karn blocks or becomes blocked, it gets -4/+4 until end of turn.
//! {1}: Target noncreature artifact becomes an artifact creature with power and toughness each
//! equal to its mana value until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KarnSilverGolem
    .abilities(&[
        Ability::triggered(&Trigger::BLOCKS_OR_BECOMES_BLOCKED).effect(&modify(
            this(),
            &[Modification::ModifyPt(-4, 4)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{1}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Not(&Filter::Types(Types::CREATURE)),
                ]),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::SetBasePt(
                        &Amount::ManaValue(target()),
                        &Amount::ManaValue(target()),
                    ),
                    Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();
