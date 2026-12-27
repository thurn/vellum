// Generated from the card store by `just card header`: notes go below the end marker.
//! Ignite Memories {4}{R}
//! Sorcery
//!
//! Target player reveals a card at random from their hand. Ignite Memories deals damage to that
//! player equal to that card's mana value.
//! Storm (When you cast this spell, copy it for each spell cast before it this turn. You may choose
//! new targets for the copies.)
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IgniteMemories
    .abilities(&[
        Ability::spell()
            .recipient_first()
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                choose_at_random(hand_of(&target_player())),
                reveal(those()),
                Effect::DealDamage {
                    to: Recipients::Players(target_player()),
                    amount: Amount::ManaValue(those()),
                },
            ])),
        Ability::storm(),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MEMORIES: &str = Card::IgniteMemories;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Ignite Memories and its storm copy each deal the revealed card's mana value",
    )
    .battlefield(
        P0,
        &[
            Card::Plains,
            Card::Mountain,
            Card::Mountain,
            Card::Mountain,
            Card::Mountain,
            Card::Mountain,
        ],
    )
    .hand(P0, &[Prop::Artifact, MEMORIES])
    .hand(P1, &[Prop::Vanilla, Prop::Vanilla])
    .actions(&[
        ME.casts(Prop::Artifact),
        Resolve,
        ME.casts(MEMORIES),
        ME.targets_player(THEM),
        // The storm trigger makes one copy, whose controller may choose a new target.
        Resolve,
        ME.targets_player(THEM),
        Resolve,
        Resolve,
        THEM.life(16),
        THEM.has(Zone::Hand, Prop::Vanilla, 2),
    ])];
}
