// Generated from the card store by `just card header`: notes go below the end marker.
//! Viashino Shanktail {3}{R}
//! Creature — Lizard Warrior, 3/1
//!
//! First strike
//! Bloodrush — {2}{R}, Discard this card: Target attacking creature gets +3/+1 and gains first
//! strike until end of turn.
// End of the generated card header.
// Provisional (unread d2784ca488bc, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViashinoShanktail
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{R}"), &[CostPart::DISCARD]))
            .in_hand()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(3, 1),
                    Modification::AddKeywords(Keywords::FIRST_STRIKE),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .flavor_words(&[FlavorWord::new(0, "Bloodrush")])
    .card();
