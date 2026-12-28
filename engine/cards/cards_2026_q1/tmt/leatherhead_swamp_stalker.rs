// Generated from the card store by `just card header`: notes go below the end marker.
//! Leatherhead, Swamp Stalker {2}{G}{G}
//! Legendary Creature — Crocodile Mutant Rogue, 5/4
//!
//! Trample
//! Leatherhead enters with a hexproof counter on her.
//! Whenever Leatherhead deals combat damage to a player, you may remove a counter from her. When
//! you do, destroy target artifact or enchantment that player controls.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeatherheadSwampStalker
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Hexproof,
            &Amount::Fixed(1),
        )),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            may(you(), &remove_any_counters(this(), 1)),
            reflexive(Condition::Did, 2),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::AnyOf(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Types(Types::ENCHANTMENT),
                    ]),
                )
                .that_player_controls(),
            )
            .effect(&destroy(target())),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(1, Reference::It)]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LEATHERHEAD: &str = Card::LeatherheadSwampStalker;
    const HEXPROOF: &[Permanent] =
        &[Permanent::new(LEATHERHEAD).counters(CounterKind::Hexproof, 1)];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Leatherhead removes her hexproof counter and destroys their artifact")
            .permanents(P0, HEXPROOF)
            .battlefield(P1, &[Prop::Artifact])
            .actions(&[
                ME.attacks_with(LEATHERHEAD),
                advance_to(1, TurnStep::CombatDamage),
                Resolve,
                ME.yes(),
                Resolve,
                ME.counters(LEATHERHEAD, CounterKind::Hexproof, 0),
                THEM.has(Zone::Graveyard, Prop::Artifact, 1),
            ]),
        Scenario::new("With nothing to destroy the counter is still removed")
            .permanents(P0, HEXPROOF)
            .actions(&[
                ME.attacks_with(LEATHERHEAD),
                advance_to(1, TurnStep::CombatDamage),
                Resolve,
                ME.yes(),
                ME.counters(LEATHERHEAD, CounterKind::Hexproof, 0),
                THEM.life(15),
            ]),
    ];
}
