// Generated from the card store by `just card header`: notes go below the end marker.
//! Verdant Eidolon {3}{G}
//! Creature — Spirit, 2/2
//!
//! {G}, Sacrifice this creature: Add three mana of any one color.
//! Whenever you cast a multicolored spell, you may return this card from your graveyard to your
//! hand.
// End of the generated card header.
// Provisional (unread 8035a1e9ce0a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VerdantEidolon
    .abilities(&[
        Ability::mana(
            Cost::of(mana("{G}"), &[CostPart::SACRIFICE]),
            ManaSet::any_color(3),
        ),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Multicolored))
            .in_graveyard()
            .effect(&may(you(), &return_to_hand(this()))),
    ])
    .card();
