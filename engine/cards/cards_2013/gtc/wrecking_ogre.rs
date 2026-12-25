// Generated from the card store by `just card header`: notes go below the end marker.
//! Wrecking Ogre {4}{R}
//! Creature — Ogre Warrior, 3/3
//!
//! Double strike
//! Bloodrush — {3}{R}{R}, Discard this card: Target attacking creature gets +3/+3 and gains double
//! strike until end of turn.
// End of the generated card header.
// Provisional (unread 5bfe6c76454d, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WreckingOgre
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}{R}{R}"), &[CostPart::DISCARD]))
            .in_hand()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(3, 3),
                    Modification::AddKeywords(Keywords::DOUBLE_STRIKE),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .flavor_words(&[FlavorWord::new(0, "Bloodrush")])
    .card();
