// Generated from the card store by `just card header`: notes go below the end marker.
//! Eight-and-a-Half-Tails {W}{W}
//! Legendary Creature — Fox Cleric, 2/2
//!
//! {1}{W}: Target permanent you control gains protection from white until end of turn.
//! {1}: Target spell or permanent becomes white until end of turn.
// End of the generated card header.
// Provisional (unread 6421d77087a7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EightAndAHalfTails
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{W}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Whose(&Players::You),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddProtection(Protection::Colors(
                    Colors::WHITE,
                ))],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::mana(mana("{1}")))
            .target(&TargetSpec::one(TargetKind::SpellOrPermanent, Filter::Any))
            .effect(&modify(
                target(),
                &[Modification::SetColors(Colors::WHITE)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
