// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloak and Dagger, Entwined {1}{W}{B}
//! Legendary Creature — Human Hero, 2/2
//!
//! Deathtouch, lifelink
//! When Cloak and Dagger enter, choose target opponent and up to one target creature they control.
//! They reveal their hand. You may exile a nonland card from their hand or the chosen creature
//! until Cloak and Dagger leave the battlefield.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CloakAndDaggerEntwined
    .keywords(Keywords::DEATHTOUCH.union(Keywords::LIFELINK))
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .targeting(&[
            TargetSpec::opponent(),
            TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                .controlled_by_target(0),
        ])
        .effect(&sequence(&[
            reveal(hand_of(&target_player())),
            may_choose(
                you(),
                Objects::And(
                    &cards_in(Zone::Hand, &target_player(), nonland()),
                    &nth_target(1),
                ),
                Prompt::new(Purpose::Choose).most(1),
            ),
            exile_until_this_leaves(those()),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Cloak and Dagger exiles the chosen creature")
            .battlefield(P0, &[Card::Plains, Card::Swamp, Card::Swamp])
            .battlefield(P1, &[Card::RuneclawBear])
            .hand(P0, &[Card::CloakAndDaggerEntwined])
            .hand(P1, &[Prop::Artifact])
            .actions(&[
                ME.casts(Card::CloakAndDaggerEntwined),
                Resolve,
                ME.target_count(1),
                Resolve,
                ME.yes(),
                ME.picks(Card::RuneclawBear),
                THEM.has(Zone::Exile, Card::RuneclawBear, 1),
            ]),
        Scenario::new("Cloak and Dagger exiles a nonland card from the hand")
            .battlefield(P0, &[Card::Plains, Card::Swamp, Card::Swamp])
            .battlefield(P1, &[Card::RuneclawBear])
            .hand(P0, &[Card::CloakAndDaggerEntwined])
            .hand(P1, &[Prop::Artifact])
            .actions(&[
                ME.casts(Card::CloakAndDaggerEntwined),
                Resolve,
                ME.target_count(1),
                Resolve,
                ME.yes(),
                ME.picks(Prop::Artifact),
                THEM.has(Zone::Exile, Prop::Artifact, 1),
            ]),
    ];
}
