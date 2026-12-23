// Generated from the card store by `just card header`: notes go below the end marker.
//! Auxiliary Boosters {4}{W}
//! Artifact — Equipment
//!
//! When this Equipment enters, create a 2/2 colorless Robot artifact creature token and attach this
//! Equipment to it.
//! Equipped creature gets +1/+2 and has flying.
//! Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

static ROBOT: CardDef = Token::RobotTokenC22.card();

pub static CARD: CardDef = Printed::AuxiliaryBoosters
    .abilities(&[
        when_enters(&sequence(&[
            create_tokens(you(), &ROBOT, 1),
            Effect::Attach {
                objects: this(),
                to: Objects::Those,
            },
        ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 2),
                Modification::AddKeywords(Keywords::FLYING),
            ],
        }),
        Ability::equip(mana("{3}")),
    ])
    .card()
    .creating(&[&ROBOT]);
