// Generated from the card store by `just card header`: notes go below the end marker.
//! Breeches, the Blastmaker {1}{U}{R}
//! Legendary Creature — Goblin Pirate, 3/3
//!
//! Menace
//! Whenever you cast your second spell each turn, you may sacrifice an artifact. If you do, flip a
//! coin. When you win the flip, copy that spell. You may choose new targets for the copy. When you
//! lose the flip, Breeches deals damage equal to that spell's mana value to any target.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

/// "Flip a coin. When you win the flip, ... When you lose the flip, ...": each reflexive
/// ability carries the second spell, which it may find has left the stack.
static FLIP: Effect = sequence(&[
    flip_coin(you()),
    reflexive_carrying_objects(if_you_win_the_flip(), 1, &Objects::TriggeredOn),
    reflexive_carrying_objects(if_you_lose_the_flip(), 2, &Objects::TriggeredOn),
]);

pub static CARD: CardDef = Printed::BreechesTheBlastmaker
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::casts(you(), Filter::Any).numbered(CastNumber::ByCaster(2)))
            .effect(&sequence(&[
                may(
                    you(),
                    &sacrifice_chosen(you(), Filter::Types(Types::ARTIFACT), 1),
                ),
                if_then(if_you_do(), &FLIP),
            ])),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&copy_spell(carried_object())),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::ManaValue(carried_object()),
            }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BREECHES: &str = Card::BreechesTheBlastmaker;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] = &[
        // The reflexive ability copies the second spell as it last existed on the stack.
        Scenario::new("a countered second spell is still copied")
            .interaction(&[Card::LightningBolt])
            .battlefield(
                P0,
                &[BREECHES, Card::Mountain, Card::Mountain, Card::Ornithopter],
            )
            .hand(P0, &[BOLT, BOLT])
            .battlefield(P1, &[Card::Island, Card::Island])
            .hand(P1, &[Card::Counterspell])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                ME.casts(BOLT),
                ME.targets_player(THEM),
                THEM.casts(Card::Counterspell),
                ME.yes(),
                ME.targets_player(THEM),
                Resolve,
                ME.has(Zone::Graveyard, BOLT, 2),
                THEM.life(14),
            ]),
        // The damage reads the countered spell's mana value as it last was: 1.
        Scenario::new("a lost flip deals the countered second spell's mana value")
            .interaction(&[Card::LightningBolt])
            .seed(2)
            .battlefield(
                P0,
                &[BREECHES, Card::Mountain, Card::Mountain, Card::Ornithopter],
            )
            .hand(P0, &[BOLT, BOLT])
            .battlefield(P1, &[Card::Island, Card::Island])
            .hand(P1, &[Card::Counterspell])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                ME.casts(BOLT),
                ME.targets_player(THEM),
                THEM.casts(Card::Counterspell),
                ME.yes(),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(16),
            ]),
    ];
}
