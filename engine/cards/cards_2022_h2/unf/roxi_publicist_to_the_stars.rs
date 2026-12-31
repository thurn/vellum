// Generated from the card store by `just card header`: notes go below the end marker.
//! Roxi, Publicist to the Stars {2}{U}{R}
//! Legendary Creature — Human Employee, */4
//!
//! Flying
//! Roxi's power is equal to the number of permanents you control with an art sticker plus the
//! number of cards in your graveyard with an art sticker.
//! When Roxi enters, distribute up to two art stickers among one or two nonland permanents you own.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "With an art sticker".
const WITH_ART: Filter = Filter::Stickered(Some(StickerKind::Art));

pub static CARD: CardDef = Printed::RoxiPublicistToTheStars
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[power_is(&Amount::Sum(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Whose(&Players::You),
                    WITH_ART,
                ]))),
                &Amount::Count(&cards_in(Zone::Graveyard, &Players::You, WITH_ART)),
            ))],
        }),
        when_enters(&distribute_two_art_stickers(nonland_permanent_you_own())),
    ])
    .card();
