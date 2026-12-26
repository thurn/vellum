// Generated from the card store by `just card header`: notes go below the end marker.
//! Fists of Flame {1}{R}
//! Instant
//!
//! Draw a card. Until end of turn, target creature gains trample and gets +1/+0 for each card
//! you've drawn this turn. (A creature with trample can deal excess combat damage to the player or
//! planeswalker it's attacking.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FistsOfFlame
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            draw(you(), 1),
            modify(
                target(),
                &[
                    Modification::AddKeywords(Keywords::TRAMPLE),
                    Modification::pt_by(
                        &Amount::Tally(Players::You, Tally::CardsDrawn, Span::ThisTurn),
                        &Amount::Fixed(0),
                        PtSigns::Plus,
                    ),
                ],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
