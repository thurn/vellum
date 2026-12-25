// Generated from the card store by `just card header`: notes go below the end marker.
//! Nico Minoru, Runaway {3}{R}
//! Legendary Creature — Human Warlock Hero, 2/4
//!
//! Whenever you cast a spell from anywhere other than your hand, Nico Minoru deals 2 damage to each
//! opponent.
//! {2}{R}, {T}, Discard a card: Exile cards from the top of your library until you exile a nonland
//! card. You may cast that card without paying its mana cost.
// End of the generated card header.
// Provisional (unread 1c10e2c0ddb5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NicoMinoruRunaway
    .abilities(&[
        Ability::triggered(&const { Trigger::casts_outside_hand(Players::You, Filter::Any) })
            .effect(&Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(2),
            }),
        Ability::activated(Cost::of(
            mana("{2}{R}"),
            &[CostPart::TAP, CostPart::discard(Filter::Any)],
        ))
        .effect(&Effect::ExileUntil {
            player: you(),
            matching: ExileMatch::Card {
                filter: Filter::Not(&Filter::Types(Types::LAND)),
                below: None,
            },
            when_found: &may_cast_free(you(), those()),
        }),
    ])
    .card();
