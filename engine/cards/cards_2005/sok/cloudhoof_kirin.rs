// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloudhoof Kirin {3}{U}{U}
//! Legendary Creature — Kirin Spirit, 4/4
//!
//! Flying
//! Whenever you cast a Spirit or Arcane spell, you may have target player mill X cards, where X is
//! that spell's mana value.
// End of the generated card header.
// Provisional (unread eb867b895f1b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CloudhoofKirin
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Spirit),
            Filter::Subtype(Subtype::Arcane),
        ]),
    ))
    .where_x()
    .target(&TargetSpec::player())
    .effect(&may(
        you(),
        &Effect::Mill {
            player: target_player(),
            count: Amount::ManaValue(Objects::TriggeredOn),
        },
    ))])
    .card();
