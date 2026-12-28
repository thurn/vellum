// Generated from the card store by `just card header`: notes go below the end marker.
//! Hexhaven Battalion {4}{W}{W}
//! Sorcery
//!
//! Create three 2/2 colorless Wizard Soldier creature tokens named Cadet. Empower Jace 2. (Put two
//! loyalty counters on a Jace token you control. If you don't control one, first create a blue Jace
//! planeswalker token with "[−1]: Surveil 1" and "[−3]: Draw a card.")
//! Basic landcycling {2} ({2}, Discard this card: Search your library for a basic land card, reveal
//! it, put it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CADET: CardDef = Token::Cadet.card();

pub static CARD: CardDef = Printed::HexhavenBattalion
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            create_tokens(you(), &CADET, 3),
            empower_jace(Amount::Fixed(2)),
        ])),
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::All(&[
                Filter::Supertypes(Supertypes::BASIC),
                Filter::Types(Types::LAND),
            ])),
        ),
    ])
    .card()
    .creating(&[&CADET, &JACE_TOKEN]);
