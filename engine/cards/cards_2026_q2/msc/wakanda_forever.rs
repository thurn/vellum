// Generated from the card store by `just card header`: notes go below the end marker.
//! Wakanda Forever! {4}{G}{G}
//! Sorcery
//!
//! Reveal the top six cards of your library. You may put a permanent card from among them onto the
//! battlefield with an indestructible counter on it. You may put a permanent card from among them
//! into your hand. Put the rest into your graveyard.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WakandaForever
    .abilities(&[Ability::spell().effect(&Effect::Dig {
        player: you(),
        library: None,
        look: Amount::Fixed(6),
        take: Taken::ChooseThenRevealed(
            &Choose {
                filter: Filter::Types(Types::PERMANENT),
                count: 1,
                up_to: true,
                to: PutTo::BattlefieldWithCounter(CounterKind::Indestructible),
                different: None,
            },
            &Choose {
                filter: Filter::Types(Types::PERMANENT),
                count: 1,
                up_to: true,
                to: PutTo::Hand { reveal: false },
                different: None,
            },
        ),
        top: 0,
        top_optional: false,
        rest: LibraryRest::Graveyard,
    })])
    .card();
