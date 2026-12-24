// Generated from the card store by `just card header`: notes go below the end marker.
//! Moonlit Strider {3}{W}
//! Creature — Spirit, 1/4
//!
//! Sacrifice this creature: Target creature you control gains protection from the color of your
//! choice until end of turn.
//! Soulshift 3 (When this creature dies, you may return target Spirit card with mana value 3 or
//! less from your graveyard to your hand.)
// End of the generated card header.
// Provisional (unread e86236a10b4b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoonlitStrider
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddProtection(Protection::ChosenColor)],
                Duration::EndOfTurn,
            )),
        Ability::soulshift(3),
    ])
    .card();
