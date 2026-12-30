// Generated from the card store by `just card header`: notes go below the end marker.
//! The Sound of Drums {2}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature is goaded.
//! If enchanted creature would deal combat damage to a permanent or player, it deals double that
//! damage instead.
//! {2}{R}: Return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

pub static CARD: CardDef = Printed::TheSoundOfDrums
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::GoadedMatching(Objects::AttachedTo),
            when: When::AsUsual,
        }),
        Ability::replacing(&Replacement {
            replaces: Replaced::Damage(&DamageMatch {
                source: Filter::OneOf(&Objects::AttachedTo),
                combat: Some(true),
                ..DamageMatch::ANY
            }),
            rewrite: Rewrite::Multiply(2),
        }),
        Ability::activated(Cost::mana(mana("{2}{R}")))
            .in_graveyard()
            .effect(&return_to_hand(this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("moving the Aura moves the goad and the doubled damage")
                .interaction(&[Card::AuraGraft])
                .at(1, P0, TurnStep::PrecombatMain)
                .hand(P0, &[Card::TheSoundOfDrums, Card::AuraGraft])
                .battlefield(
                    P0,
                    &[
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Island,
                        Card::Island,
                        Prop::Vanilla,
                    ],
                )
                .battlefield(P1, &[Card::GrizzlyBears])
                .library(P0, &[Card::Mountain, Card::Mountain])
                .library(P1, &[Card::Mountain, Card::Mountain])
                .actions(&[
                    ME.casts(Card::TheSoundOfDrums),
                    ME.targets(Prop::Vanilla),
                    Resolve,
                    ME.casts(Card::AuraGraft),
                    Resolve,
                    // Your own creature is no longer goaded, so you may stay back.
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.done_attacking(),
                    advance_to(2, TurnStep::DeclareAttackers),
                    // The Bears now have to attack, for twice their power.
                    THEM.attacking(Card::GrizzlyBears, 1),
                    THEM.passes(),
                    ME.answers(DecisionKind::Blocker, Pick::Done),
                    advance_to(2, TurnStep::PostcombatMain),
                    ME.life(16),
                ]),
        ];
}
