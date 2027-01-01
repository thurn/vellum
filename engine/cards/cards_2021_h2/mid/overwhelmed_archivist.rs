// Generated from the card store by `just card header`: notes go below the end marker.
//! Overwhelmed Archivist {2}{U}
//! Creature — Human Wizard, 3/2
//!
//! When this creature enters, draw a card, then discard a card.
//! Disturb {3}{U} (You may cast this card from your graveyard transformed for its disturb cost.)
//!
//! Archive Haunt
//! Creature — Spirit Wizard, 2/1
//!
//! Flying
//! Whenever this creature attacks, draw a card, then discard a card.
//! If Archive Haunt would be put into a graveyard from anywhere, exile it instead.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::OverwhelmedArchivist,
    PrintedShape::OverwhelmedArchivist,
    &[
        Printed::OverwhelmedArchivist
            .abilities(&[when_enters(&sequence(&[draw(you(), 1), discard(you(), 1)]))])
            .casting(&[CastingOption::Disturb(mana("{3}{U}"))]),
        Printed::ArchiveHaunt
            .keywords(Keywords::FLYING)
            .abilities(&[
                whenever_attacks(&sequence(&[draw(you(), 1), discard(you(), 1)])),
                Ability::replacing(&Replacement::put_into(
                    &Filter::Named("Archive Haunt"),
                    Zone::Graveyard,
                    Zone::Exile,
                )),
            ])
            .casting(&[CastingOption::Disturb(mana("{3}{U}"))]),
    ],
);
