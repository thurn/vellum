// Generated from the card store by `just card header`: notes go below the end marker.
//! Kyoki, Sanity's Eclipse {4}{B}{B}
//! Legendary Creature — Demon Spirit, 6/4
//!
//! Whenever you cast a Spirit or Arcane spell, target opponent exiles a card from their hand.
// End of the generated card header.
// Provisional (unread 18d92b32171e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KyokiSanitysEclipse
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Spirit),
            Filter::Subtype(Subtype::Arcane),
        ]),
    ))
    .target(&TargetSpec::opponent())
    .effect(&sequence(&[
        choose(
            target_player(),
            cards_in(Zone::Hand, &target_player(), Filter::Any),
            Prompt::new(Purpose::Choose)
                .most(1)
                .places(Place::Exile, Place::None),
        ),
        exile(those()),
    ]))])
    .card();
