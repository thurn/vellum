// Generated from the card store by `just card header`: notes go below the end marker.
//! Wasteland Viper {G}
//! Creature — Snake, 1/2
//!
//! Deathtouch
//! Bloodrush — {G}, Discard this card: Target attacking creature gets +1/+2 and gains deathtouch
//! until end of turn.
// End of the generated card header.
// Provisional (unread 76a99d9c2ea0, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WastelandViper
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::activated(Cost::of(mana("{G}"), &[CostPart::DISCARD]))
            .in_hand()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(1, 2),
                    Modification::AddKeywords(Keywords::DEATHTOUCH),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .flavor_words(&[FlavorWord::new(0, "Bloodrush")])
    .card();
