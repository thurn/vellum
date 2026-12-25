// Generated from the card store by `just card header`: notes go below the end marker.
//! Ruination Rioter {R}{G}
//! Creature — Human Berserker, 2/2
//!
//! When this creature dies, you may have it deal damage to any target equal to the number of land
//! cards in your graveyard.
// End of the generated card header.
// Provisional (unread dd278ae7dfa6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::RuinationRioter
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .recipient_first()
        .target(&TargetSpec::any_target())
        .effect(&may(
            you(),
            &Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::LAND),
                )),
            },
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
