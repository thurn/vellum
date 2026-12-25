// Generated from the card store by `just card header`: notes go below the end marker.
//! March of Otherworldly Light {X}{W}
//! Instant
//!
//! As an additional cost to cast this spell, you may exile any number of white cards from your
//! hand. This spell costs {2} less to cast for each card exiled this way.
//! Exile target artifact, creature, or enchantment with mana value X or less.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarchOfOtherworldlyLight
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::ENCHANTMENT),
                ]),
                mana_value_at_most_x(),
            ]),
        ))
        .effect(&exile(target()))])
    .casting(&[CastingOption::ReducingExileFromHand {
        filter: Filter::Colors(Colors::WHITE),
        less: 2,
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "March of Otherworldly Light with X at 2 exiles a creature of mana value 2",
    )
    .battlefield(P0, &[Card::Plains, Card::Plains, Card::Plains])
    .battlefield(P1, &[Prop::GreenCreature, Prop::ColorlessCreature])
    .hand(P0, &[Card::MarchOfOtherworldlyLight])
    .actions(&[
        ME.casts(Card::MarchOfOtherworldlyLight),
        ME.x(2),
        ME.targets(Prop::GreenCreature),
        Resolve,
        THEM.has(Zone::Exile, Prop::GreenCreature, 1),
        THEM.controls(Prop::ColorlessCreature, 1),
    ])];
}
