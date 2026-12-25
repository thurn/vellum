// Generated from the card store by `just card header`: notes go below the end marker.
//! Jace, Unraveler of Secrets {3}{U}{U}
//! Legendary Planeswalker — Jace, loyalty 5
//!
//! +1: Scry 1, then draw a card.
//! −2: Return target creature to its owner's hand.
//! −8: You get an emblem with "Whenever an opponent casts their first spell each turn, counter that
//! spell."
// End of the generated card header.
// Provisional (unread 0df3e4926365, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static EMBLEM: CardDef = card(
    "Jace, Unraveler of Secrets Emblem",
    &[Face::EMPTY.abilities(&[Ability::triggered(
        &Trigger::casts(Players::EachOpponent, Filter::Any).numbered(CastNumber::ByCaster(1)),
    )
    .effect(&counter(Objects::TriggeredOn))])],
);

pub static CARD: CardDef = Printed::JaceUnravelerOfSecrets
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .joined(&[vellum_card::Join::Then])
            .effect(&sequence(&[scry(you(), 1), draw(you(), 1)])),
        Ability::activated(Cost::loyalty(-2))
            .target(&TargetSpec::creature())
            .effect(&return_to_hand(target())),
        Ability::activated(Cost::loyalty(-8)).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .card()
    .creating(&[&EMBLEM]);
