// Generated from the card store by `just card header`: notes go below the end marker.
//! The Bath Song {3}{U}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I, II — Draw two cards, then discard a card.
//! III — Shuffle any number of target cards from your graveyard into your library. Add {U}{U}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheBathSong
    .abilities(&[
        Ability::chapters::<1, 2>().effect(&sequence(&[draw(you(), 2), discard(you(), 1)])),
        Ability::chapter(3)
            .target(&TargetSpec::up_to(
                u8::MAX,
                TargetKind::GraveyardCard,
                Filter::Whose(&Players::You),
            ))
            .effect(&sequence(&[
                shuffle_into(you(), target()),
                add_mana_of_kind(you(), ManaColor::Blue, Amount::Fixed(2)),
            ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
