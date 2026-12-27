// Generated from the card store by `just card header`: notes go below the end marker.
//! Singe-Mind Ogre {2}{B}{R}
//! Creature — Ogre Mutant, 3/2
//!
//! When this creature enters, target player reveals a card at random from their hand, then loses
//! life equal to that card's mana value.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SingeMindOgre
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            choose_at_random(hand_of(&target_player())),
            reveal(those()),
            Effect::LoseLife {
                player: target_player(),
                amount: Amount::ManaValue(those()),
            },
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then])
        .refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const OGRE: &str = Card::SingeMindOgre;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "The revealed card stays in hand and its owner loses life equal to its mana value",
    )
    .battlefield(
        P0,
        &[Card::Swamp, Card::Swamp, Card::Mountain, Card::Mountain],
    )
    .hand(P0, &[OGRE])
    .hand(P1, &[Prop::GreenCreature])
    .actions(&[
        ME.casts(OGRE),
        Resolve,
        ME.targets_player(THEM),
        Resolve,
        THEM.life(18),
        ME.life(20),
        THEM.has(Zone::Hand, Prop::GreenCreature, 1),
    ])];
}
