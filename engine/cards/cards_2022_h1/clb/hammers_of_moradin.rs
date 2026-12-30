// Generated from the card store by `just card header`: notes go below the end marker.
//! Hammers of Moradin {2}{W}
//! Creature — Dwarf Cleric, 3/3
//!
//! Myriad (Whenever this creature attacks, for each opponent other than defending player, you may
//! create a token copy that's tapped and attacking that player or a planeswalker they control.
//! Exile the tokens at end of combat.)
//! Whenever this creature attacks, for each opponent, tap up to one target creature that player
//! controls.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HammersOfMoradin
    .abilities(&[
        Ability::myriad(),
        Ability::triggered(&Trigger::ATTACKS)
            .target(
                &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                    .for_each_opponent(),
            )
            .effect(&Effect::Tap(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HAMMERS: &str = Card::HammersOfMoradin;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("The attack taps only the creature chosen")
        .battlefield(P0, &[HAMMERS])
        .battlefield(P1, &[Prop::Vanilla, Prop::Flier])
        .actions(&[
            ME.attacks_with(HAMMERS),
            ME.chooses(DecisionKind::TriggerOrder, HAMMERS),
            ME.target_count(1),
            ME.targets(Prop::Flier),
            Resolve,
            Resolve,
            THEM.tapped(Prop::Flier, 1),
            THEM.tapped(Prop::Vanilla, 0),
        ])];
}
