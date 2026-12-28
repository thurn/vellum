// Generated from the card store by `just card header`: notes go below the end marker.
//! Devoted Caretaker {W}
//! Creature — Human Cleric, 1/2
//!
//! {W}, {T}: Target permanent you control gains protection from instant spells and from sorcery
//! spells until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DevotedCaretaker
    .abilities(
        &[Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::permanent(Filter::Whose(&Players::You)))
            .effect(&modify(
                target(),
                &[
                    Modification::AddProtection(Protection::From(&Filter::All(&[
                        Filter::InZone(Zone::Stack),
                        Filter::Types(Types::INSTANT),
                    ]))),
                    Modification::AddProtection(Protection::From(&Filter::All(&[
                        Filter::InZone(Zone::Stack),
                        Filter::Types(Types::SORCERY),
                    ]))),
                ],
                Duration::EndOfTurn,
            ))],
    )
    .card();
