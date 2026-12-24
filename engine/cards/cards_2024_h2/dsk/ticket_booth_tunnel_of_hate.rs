// Generated from the card store by `just card header`: notes go below the end marker.
//! Ticket Booth {2}{R}
//! Enchantment — Room
//!
//! When you unlock this door, manifest dread.
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
//!
//! Tunnel of Hate {4}{R}{R}
//! Enchantment — Room
//!
//! Whenever you attack, target attacking creature gains double strike until end of turn.
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = room(&doors(
    Card::TicketBoothTunnelOfHate,
    &halves(
        Printed::TicketBooth.abilities(&[when_unlocked(&manifest_dread(you()))]),
        Printed::TunnelOfHate.abilities(&[Ability::triggered(&Trigger::attack(Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
                Duration::EndOfTurn,
            ))]),
    ),
));
