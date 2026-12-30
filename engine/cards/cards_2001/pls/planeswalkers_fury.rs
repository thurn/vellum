// Generated from the card store by `just card header`: notes go below the end marker.
//! Planeswalker's Fury {2}{R}
//! Enchantment
//!
//! {3}{R}: Target opponent reveals a card at random from their hand. This enchantment deals damage
//! equal to that card's mana value to that player. Activate only as a sorcery.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlaneswalkersFury
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{R}")))
        .as_a_sorcery()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            choose_at_random(hand_of(&target_player())),
            reveal(those()),
            Effect::DealDamage {
                to: Recipients::Players(target_player()),
                amount: Amount::ManaValue(those()),
            },
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FURY: &str = Card::PlaneswalkersFury;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Planeswalker's Fury deals the revealed card's mana value to that opponent",
    )
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(
        P0,
        &[
            FURY,
            Card::Mountain,
            Card::Mountain,
            Card::Mountain,
            Card::Mountain,
        ],
    )
    .hand(P1, &[Prop::Sorcery])
    .actions(&[
        ME.activates(FURY, 0),
        Resolve,
        THEM.life(19),
        THEM.has(Zone::Hand, Prop::Sorcery, 1),
    ])];
}
