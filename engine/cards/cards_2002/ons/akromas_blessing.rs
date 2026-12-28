// Generated from the card store by `just card header`: notes go below the end marker.
//! Akroma's Blessing {2}{W}
//! Instant
//!
//! Choose a color. Creatures you control gain protection from the chosen color until end of turn.
//! Cycling {W} ({W}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AkromasBlessing
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            choose_value(you(), ChosenKind::Color),
            modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::AddProtection(Protection::ChosenColor)],
                Duration::EndOfTurn,
            ),
        ])),
        Ability::cycling(mana("{W}")),
    ])
    .card();
