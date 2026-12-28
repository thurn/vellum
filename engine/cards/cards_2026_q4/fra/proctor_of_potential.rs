// Generated from the card store by `just card header`: notes go below the end marker.
//! Proctor of Potential {W}{U}
//! Creature — Human Cleric, 3/1
//!
//! Whenever this creature or another creature you control enters, surveil 1. (Look at the top card
//! of your library. You may put it into your graveyard.)
//! {W}{U}: Return this card from your graveyard to the battlefield with a finality counter on it.
//! Activate only if you've scried or surveilled this turn. (If a creature with a finality counter
//! on it would die, exile it instead.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

const CREATURE_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(creature_you_control()),
);

pub static CARD: CardDef = Printed::ProctorOfPotential
    .abilities(&[
        Ability::triggered(&CREATURE_ENTERS).effect(&surveil(you(), 1)),
        Ability::activated(Cost::mana(mana("{W}{U}")))
            .only_if(&you_scried_or_surveilled())
            .in_graveyard()
            .effect(&put_onto_battlefield(&PutOnto {
                objects: this(),
                under: None,
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[(CounterKind::Finality, Amount::Fixed(1))],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            })),
    ])
    .card();
