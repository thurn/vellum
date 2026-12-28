// Generated from the card store by `just card header`: notes go below the end marker.
//! Elder Pine of Jukai {2}{G}
//! Creature — Spirit, 2/1
//!
//! Whenever you cast a Spirit or Arcane spell, reveal the top three cards of your library. Put all
//! land cards revealed this way into your hand and the rest on the bottom of your library in any
//! order.
//! Soulshift 2 (When this creature dies, you may return target Spirit card with mana value 2 or
//! less from your graveyard to your hand.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElderPineOfJukai
    .abilities(&[
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Spirit),
                Filter::Subtype(Subtype::Arcane),
            ]),
        ))
        .effect(&Effect::Dig {
            player: you(),
            library: None,
            look: Amount::Fixed(3),
            take: Taken::ChooseRevealed(&Choose {
                count: u8::MAX,
                up_to: false,
                filter: Filter::Types(Types::LAND),
                to: PutTo::Hand { reveal: false },
                different: None,
            }),
            top: 0,
            top_optional: false,
            rest: LibraryRest::Bottom(LibraryOrder::Any),
        }),
        Ability::soulshift(2),
    ])
    .card();
