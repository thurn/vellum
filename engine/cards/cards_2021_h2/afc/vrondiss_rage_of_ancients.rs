// Generated from the card store by `just card header`: notes go below the end marker.
//! Vrondiss, Rage of Ancients {3}{R}{G}
//! Legendary Creature — Dragon Barbarian, 5/4
//!
//! Enrage — Whenever Vrondiss is dealt damage, you may create a 5/4 red and green Dragon Spirit
//! creature token with "When this token deals damage, sacrifice it."
//! Whenever you roll one or more dice, you may have Vrondiss deal 1 damage to itself.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The token's "When this token deals damage, sacrifice it."
static DRAGON_SPIRIT: CardDef = Token::DragonSpiritToken
    .abilities(&[Ability::triggered(&Trigger::DEALS_DAMAGE).effect(&sacrifice(this()))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

pub static CARD: CardDef = Printed::VrondissRageOfAncients
    .abilities(&[
        Ability::triggered(&Trigger::IS_DEALT_DAMAGE)
            .enrage()
            .effect(&may(you(), &create_tokens(you(), &DRAGON_SPIRIT, 1))),
        Ability::triggered(&Trigger::rolled_dice(Players::You)).effect(&may(
            you(),
            &Effect::DealDamage {
                to: Recipients::Permanents(this()),
                amount: Amount::Fixed(1),
            },
        )),
    ])
    .card()
    .creating(&[&DRAGON_SPIRIT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const VRONDISS: &str = Card::VrondissRageOfAncients;
    const TOKEN: &str = "Dragon Spirit Token";

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("the Dragon Spirit is sacrificed after dealing only 1 damage")
                .interaction(&[Card::LightningBolt, Card::Diminish])
                .hand(P0, &[Card::LightningBolt, Card::Diminish])
                .battlefield(P0, &[VRONDISS, Card::Mountain, Card::Island])
                .library(P0, &[Card::Island, Card::Island])
                .library(P1, &[Card::Island, Card::Island])
                .actions(&[
                    ME.casts(Card::LightningBolt),
                    ME.targets(VRONDISS),
                    Resolve,
                    Resolve,
                    ME.yes(),
                    ME.passes(),
                    ME.passes(),
                    ME.done_attacking(),
                    advance_to(3, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(TOKEN),
                    ME.done_attacking(),
                    ME.casts(Card::Diminish),
                    ME.targets(TOKEN),
                    Resolve,
                    advance_to(3, TurnStep::PostcombatMain),
                    THEM.life(19),
                    ME.controls(TOKEN, 0),
                ]),
        ];
}
