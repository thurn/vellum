// Generated from the card store by `just card header`: notes go below the end marker.
//! Entropic Eidolon {3}{B}
//! Creature — Spirit, 2/2
//!
//! {B}, Sacrifice this creature: Target player loses 1 life and you gain 1 life.
//! Whenever you cast a multicolored spell, you may return this card from your graveyard to your
//! hand.
// End of the generated card header.
// Provisional (unread bf213ee7de88, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EntropicEidolon
    .abilities(&[
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                lose_life(target_player(), 1),
                gain_life(you(), 1),
            ])),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Multicolored))
            .in_graveyard()
            .effect(&may(you(), &return_to_hand(this()))),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
