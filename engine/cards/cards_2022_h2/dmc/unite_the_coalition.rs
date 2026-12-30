// Generated from the card store by `just card header`: notes go below the end marker.
//! Unite the Coalition {2}{W}{U}{B}{R}{G}
//! Instant
//!
//! Choose five. You may choose the same mode more than once.
//! • Target permanent phases out.
//! • Target player draws a card.
//! • Exile target player's graveyard.
//! • Unite the Coalition deals 2 damage to any target.
//! • Destroy target artifact or enchantment.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UniteTheCoalition
    .abilities(&[Ability::modal(
        &Modal::choose(
            ModeCount::exactly(5),
            &[
                Mode::new(&phase_out(target()), &[TargetSpec::permanent(Filter::Any)]),
                Mode::new(
                    &Effect::Draw {
                        player: target_player(),
                        count: Amount::Fixed(1),
                    },
                    &[TargetSpec::player()],
                ),
                Mode::new(&exile(graveyard_of(&target_player())), &[TargetSpec::player()]),
                Mode::new(&deal_damage_to_any_target(2), &[TargetSpec::any_target()]),
                Mode::new(
                    &destroy(target()),
                    &[TargetSpec::permanent(Filter::Types(
                        Types::ARTIFACT.union(Types::ENCHANTMENT),
                    ))],
                ),
            ],
        )
        .repeating(),
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
