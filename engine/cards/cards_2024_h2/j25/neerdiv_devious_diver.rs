// Generated from the card store by `just card header`: notes go below the end marker.
//! Neerdiv, Devious Diver {2}{U}
//! Legendary Creature — Merfolk Rogue, 2/2
//!
//! Whenever Neerdiv becomes tapped, target player mills cards equal to its power.
//! Whenever you cast a spell from your graveyard or activate an ability of a card in your
//! graveyard, draw a card and put a +1/+1 counter on Neerdiv.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Or activate an ability of a card in your graveyard."
const ACTIVATES: Trigger = Trigger::activates_ability_of_a_graveyard_card(Players::You);

pub static CARD: CardDef = Printed::NeerdivDeviousDiver
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TAPPED)
            .target(&TargetSpec::player())
            .effect(&Effect::Mill {
                player: target_player(),
                count: Amount::Power(Objects::This),
            }),
        Ability::triggered(
            &const {
                Trigger::casts_from(Players::You, Filter::Owned(&Players::You), Zone::Graveyard)
                    .also(&ACTIVATES)
            },
        )
        .effect(&sequence(&[
            draw(you(), 1),
            add_counters(this(), CounterKind::PlusOne, 1),
        ])),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).joined(&[Join::And]),
    ])
    .card();
