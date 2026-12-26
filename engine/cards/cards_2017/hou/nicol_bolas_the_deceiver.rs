// Generated from the card store by `just card header`: notes go below the end marker.
//! Nicol Bolas, the Deceiver {5}{U}{B}{R}
//! Legendary Planeswalker — Bolas, loyalty 5
//!
//! +3: Each opponent loses 3 life unless that player sacrifices a nonland permanent of their choice
//! or discards a card.
//! −3: Destroy target creature. Draw a card.
//! −11: Nicol Bolas deals 7 damage to each opponent. You draw seven cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SACRIFICE: [CostPart; 1] = [CostPart::sacrifice(nonland())];
static DISCARD: [CostPart; 1] = [CostPart::discard(Filter::Any)];
static EITHER: [Cost; 2] = [Cost::of_parts(&SACRIFICE), Cost::of_parts(&DISCARD)];
static EITHER_PART: [CostPart; 1] = [CostPart::OneOf(&EITHER)];

pub static CARD: CardDef = Printed::NicolBolasTheDeceiver
    .abilities(&[
        Ability::activated(Cost::loyalty(3)).effect(&Effect::LoseLifeUnlessEach {
            players: each_opponent(),
            times: &Amount::Fixed(1),
            life: 3,
            cost: Cost::of_parts(&EITHER_PART),
        }),
        Ability::activated(Cost::loyalty(-3))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[destroy(target()), draw(you(), 1)])),
        Ability::activated(Cost::loyalty(-11)).effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(7),
            },
            draw(you(), 7),
        ])),
    ])
    .wordings(&[
        Wording::of(1).joined(&[Join::Stop]),
        Wording::of(2).says_you().joined(&[Join::Stop]),
    ])
    .card();
