// Generated from the card store by `just card header`: notes go below the end marker.
//! Kagha, Shadow Archdruid {2}{B}{G}
//! Legendary Creature — Elf Druid, 1/4
//!
//! Whenever Kagha attacks, it gains deathtouch until end of turn. Mill two cards. (Put the top two
//! cards of your library into your graveyard.)
//! Once during each of your turns, you may play a land or cast a permanent spell from among cards
//! in your graveyard that were put there from your library this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A permanent spell from among cards in your graveyard that were put there from your library this
/// turn."
static FROM_YOUR_LIBRARY: EachTurnAmong = EachTurnAmong {
    spells: Filter::Types(Types::PERMANENT),
    cards: Filter::PutIntoGraveyardThisTurn {
        from: Some(Zone::Library),
    },
};

pub static CARD: CardDef = Printed::KaghaShadowArchdruid
    .abilities(&[
        whenever_attacks(&sequence(&[
            modify(
                this(),
                &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
                Duration::EndOfTurn,
            ),
            mill(you(), 2),
        ])),
        Ability::play_one_from_graveyard_each_turn_among(&FROM_YOUR_LIBRARY),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
