// Generated from the card store by `just card header`: notes go below the end marker.
//! Enigma Eidolon {3}{U}
//! Creature — Spirit, 2/2
//!
//! {U}, Sacrifice this creature: Target player mills three cards.
//! Whenever you cast a multicolored spell, you may return this card from your graveyard to your
//! hand.
// End of the generated card header.
// Provisional (unread 308406398453, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnigmaEidolon
    .abilities(&[
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::player())
            .effect(&mill(target_player(), 3)),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Multicolored))
            .in_graveyard()
            .effect(&may(you(), &return_to_hand(this()))),
    ])
    .card();
