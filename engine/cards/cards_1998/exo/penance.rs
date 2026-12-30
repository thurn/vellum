// Generated from the card store by `just card header`: notes go below the end marker.
//! Penance {2}{W}
//! Enchantment
//!
//! Put a card from your hand on top of your library: The next time a black or red source of your
//! choice would deal damage this turn, prevent that damage.
// End of the generated card header.
// Provisional (proof, no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Penance
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::put_on_top(Filter::Any)])).effect(
            &prevent_next_damage_by_chosen_source(&Filter::Colors(
                Colors::BLACK.union(Colors::RED),
            )),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("the next damage of a red spell is prevented")
            .interaction(&[Card::LightningBolt])
            .battlefield(P0, &[Card::Penance])
            .hand(P0, &[Card::Island])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[Card::LightningBolt])
            .actions(&[
                ME.passes(),
                THEM.casts(Card::LightningBolt),
                THEM.targets_player(ME),
                ME.activates(Card::Penance, 0),
                Resolve,
                Resolve,
                ME.life(20),
                ME.library_top(&[Card::Island]),
            ]),
    ];
}
