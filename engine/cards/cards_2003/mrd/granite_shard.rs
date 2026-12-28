// Generated from the card store by `just card header`: notes go below the end marker.
//! Granite Shard {3}
//! Artifact
//!
//! {3}, {T} or {R}, {T}: This artifact deals 1 damage to any target.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GraniteShard
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::OneOf(&[Cost::mana(mana("{3}")), Cost::mana(mana("{R}"))]),
        CostPart::TAP,
    ]))
    .target(&TargetSpec::any_target())
    .effect(&deal_damage_to_any_target(1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // {R} isn't there to pay, so {3} is the only way and nothing is asked.
        Scenario::new("three Plains pay for Granite Shard with {3}")
            .battlefield(
                P0,
                &[Card::GraniteShard, Card::Plains, Card::Plains, Card::Plains],
            )
            .actions(&[
                ME.activates(Card::GraniteShard, 0),
                ME.targets_player(THEM),
                ME.tapped(Card::Plains, 3),
                ME.tapped(Card::GraniteShard, 1),
                Resolve,
                THEM.life(19),
            ]),
        // Both ways can be paid, so the player says which.
        Scenario::new("three Mountains pay for Granite Shard with {R} if the player says so")
            .battlefield(
                P0,
                &[
                    Card::GraniteShard,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .actions(&[
                ME.activates(Card::GraniteShard, 0),
                ME.targets_player(THEM),
                ME.chooses_number(1),
                ME.tapped(Card::Mountain, 1),
                ME.tapped(Card::GraniteShard, 1),
                Resolve,
                THEM.life(19),
            ]),
    ];
}
