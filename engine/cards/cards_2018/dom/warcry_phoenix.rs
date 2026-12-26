// Generated from the card store by `just card header`: notes go below the end marker.
//! Warcry Phoenix {3}{R}
//! Creature — Phoenix, 2/2
//!
//! Flying, haste
//! Whenever you attack with three or more creatures, you may pay {2}{R}. If you do, return this
//! card from your graveyard to the battlefield tapped and attacking.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Defenders;

pub static CARD: CardDef = Printed::WarcryPhoenix
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[Ability::triggered(&Trigger::attack_with(
        Players::You,
        creature(),
        Declared::at_least(3),
    ))
    .in_graveyard()
    .effect(&sequence(&[
        may_pay(you(), mana("{2}{R}")),
        if_then(
            if_you_do(),
            &put_onto_battlefield(&PutOnto {
                objects: this(),
                under: None,
                tapped: true,
                linked: false,
                attacking: Some(Attacking::Players(Defenders::EachOpponent)),
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
        ),
    ]))])
    .card();
