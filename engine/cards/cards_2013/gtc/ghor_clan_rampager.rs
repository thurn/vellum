// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghor-Clan Rampager {2}{R}{G}
//! Creature — Beast, 4/4
//!
//! Trample
//! Bloodrush — {R}{G}, Discard this card: Target attacking creature gets +4/+4 and gains trample
//! until end of turn.
// End of the generated card header.
// Provisional (unread 3f2a3701303f, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhorClanRampager
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::activated(Cost::of(mana("{R}{G}"), &[CostPart::DISCARD]))
            .in_hand()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(4, 4),
                    Modification::AddKeywords(Keywords::TRAMPLE),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .flavor_words(&[FlavorWord::new(0, "Bloodrush")])
    .card();
