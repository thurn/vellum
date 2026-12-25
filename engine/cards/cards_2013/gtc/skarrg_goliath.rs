// Generated from the card store by `just card header`: notes go below the end marker.
//! Skarrg Goliath {6}{G}{G}
//! Creature — Beast, 9/9
//!
//! Trample
//! Bloodrush — {5}{G}{G}, Discard this card: Target attacking creature gets +9/+9 and gains trample
//! until end of turn.
// End of the generated card header.
// Provisional (unread d78f36d88838, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkarrgGoliath
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::activated(Cost::of(mana("{5}{G}{G}"), &[CostPart::DISCARD]))
            .in_hand()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(9, 9),
                    Modification::AddKeywords(Keywords::TRAMPLE),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .flavor_words(&[FlavorWord::new(0, "Bloodrush")])
    .card();
