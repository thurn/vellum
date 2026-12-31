// Generated from the card store by `just card header`: notes go below the end marker.
//! Clandestine Chameleon {3}{G}
//! Creature — Lizard Guest, 4/3
//!
//! When Clandestine Chameleon enters, you get {TK}{TK}, then you may put a sticker on a nonland
//! permanent you own.
//! Clandestine Chameleon has all abilities of ability stickers on other permanents you own and
//! cards in your graveyard.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Other permanents you own and cards in your graveyard".
static ELSEWHERE: Objects = Objects::And(
    &Objects::Other(&permanents(Filter::Owned(&Players::You))),
    &Objects::All {
        zone: Zone::Graveyard,
        filter: Filter::Owned(&Players::You),
    },
);

pub static CARD: CardDef = Printed::ClandestineChameleon
    .abilities(&[
        when_enters(&sequence(&[
            add_player_counters(you(), CounterKind::Ticket, 2),
            may_put_sticker(nonland_permanent_you_own()),
        ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::StickerAbilities(&ELSEWHERE)],
        }),
    ])
    .card();
