// Generated from the card store by `just card header`: notes go below the end marker.
//! Zaffai, Thunder Conductor {2}{U}{R}
//! Legendary Creature — Human Shaman, 1/4
//!
//! Magecraft — Whenever you cast or copy an instant or sorcery spell, scry 1. If that spell's mana
//! value is 5 or greater, create a 4/4 blue and red Elemental creature token. If that spell's mana
//! value is 10 or greater, Zaffai deals 10 damage to an opponent chosen at random.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Elemental Expressionist
static ELEMENTAL: CardDef = Token::ElementalToken.card();

/// "That spell's mana value is `least` or greater."
const fn mana_value_at_least(least: u8) -> Condition {
    Condition::Compare(
        Amount::ManaValue(Objects::TriggeredOn),
        Comparison::AtLeast,
        Amount::Fixed(least),
    )
}

pub static CARD: CardDef = Printed::ZaffaiThunderConductor
    .abilities(&[Ability::triggered(
        &const { Trigger::casts_or_copies(Players::You, instant_or_sorcery()) },
    )
    .magecraft()
    .effect(&sequence(&[
        scry(you(), 1),
        if_then(mana_value_at_least(5), &create_tokens(you(), &ELEMENTAL, 1)),
        if_then(
            mana_value_at_least(10),
            &Effect::DealDamage {
                to: Recipients::RandomOpponent,
                amount: Amount::Fixed(10),
            },
        ),
    ]))])
    .card()
    .creating(&[&ELEMENTAL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use crate::tokens::ELEMENTAL_TOKEN;

    const ZAFFAI: &str = Card::ZaffaiThunderConductor;
    const BLAZE: &str = Card::Blaze;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Zaffai only scries for a cheap spell")
            .interaction(&[BLAZE])
            .battlefield(P0, &[ZAFFAI, Card::Mountain, Card::Mountain])
            .hand(P0, &[BLAZE])
            .actions(&[
                ME.casts(BLAZE),
                ME.x(1),
                ME.targets_player(THEM),
                // The magecraft trigger, then its scry, then the Blaze.
                Resolve,
                ME.done_picking(),
                Resolve,
                ME.controls(ELEMENTAL_TOKEN, 0),
                THEM.life(19),
            ]),
        Scenario::new("Zaffai creates an Elemental for a spell with mana value 5")
            .interaction(&[BLAZE])
            .battlefield(
                P0,
                &[
                    ZAFFAI,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[BLAZE])
            .actions(&[
                ME.casts(BLAZE),
                ME.x(4),
                ME.targets_player(THEM),
                Resolve,
                ME.done_picking(),
                ME.controls(ELEMENTAL_TOKEN, 1),
                THEM.life(20),
                Resolve,
                THEM.life(16),
            ]),
        Scenario::new("Zaffai also deals 10 damage for a spell with mana value 10")
            .interaction(&[BLAZE])
            .battlefield(
                P0,
                &[
                    ZAFFAI,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[BLAZE])
            .actions(&[
                ME.casts(BLAZE),
                ME.x(9),
                ME.targets_player(THEM),
                Resolve,
                ME.done_picking(),
                ME.controls(ELEMENTAL_TOKEN, 1),
                THEM.life(1),
            ]),
    ];
}
