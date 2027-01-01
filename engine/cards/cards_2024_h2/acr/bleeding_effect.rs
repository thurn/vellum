// Generated from the card store by `just card header`: notes go below the end marker.
//! Bleeding Effect {2}{W}{B}
//! Enchantment
//!
//! At the beginning of combat on your turn, creatures you control gain flying until end of turn if
//! a creature card in your graveyard has flying. The same is true for first strike, double strike,
//! deathtouch, hexproof, indestructible, lifelink, menace, reach, trample, and vigilance.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A creature card in your graveyard."
const IN_YOUR_GRAVEYARD: LentFrom = LentFrom::Graveyards(Filter::All(&[creature(), yours()]));

/// The keywords it names. A card's "hexproof from [quality]" is gained with the same quality.
const NAMED: Keywords = Keywords::FLYING
    .union(Keywords::FIRST_STRIKE)
    .union(Keywords::DOUBLE_STRIKE)
    .union(Keywords::DEATHTOUCH)
    .union(Keywords::HEXPROOF_FAMILY)
    .union(Keywords::INDESTRUCTIBLE)
    .union(Keywords::LIFELINK)
    .union(Keywords::MENACE)
    .union(Keywords::REACH)
    .union(Keywords::TRAMPLE)
    .union(Keywords::VIGILANCE);

pub static CARD: CardDef = Printed::BleedingEffect
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &modify(
                permanents(creature_you_control()),
                &[Modification::BorrowKeywords {
                    keywords: NAMED,
                    from: &IN_YOUR_GRAVEYARD,
                }],
                Duration::EndOfTurn,
            ),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // Knight of Grace in the graveyard has hexproof from black and first strike, so the black
        // Murder can target only the opponent's own two creatures.
        Scenario::new("creatures gain hexproof from black from a card in the graveyard")
            .interaction(&[Card::KnightOfGrace, Card::Murder])
            .battlefield(P0, &[Card::BleedingEffect, Prop::Vanilla])
            .graveyard(P0, &[Card::KnightOfGrace])
            .battlefield(
                P1,
                &[
                    Prop::Flier,
                    Prop::GreenCreature,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .hand(P1, &[Card::Murder])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                Resolve,
                ME.passes(),
                THEM.casts(Card::Murder),
                Action::assert(Assertion::Decision {
                    player: P1,
                    kind: DecisionKind::Target,
                    candidates: 2,
                }),
            ]),
        // The same hexproof does not stop the red Lightning Bolt, which can target all three
        // creatures and both players.
        Scenario::new("creatures gain only hexproof from black, not plain hexproof")
            .interaction(&[Card::KnightOfGrace, Card::LightningBolt])
            .battlefield(P0, &[Card::BleedingEffect, Prop::Vanilla])
            .graveyard(P0, &[Card::KnightOfGrace])
            .battlefield(P1, &[Prop::Flier, Prop::GreenCreature, Card::Mountain])
            .hand(P1, &[Card::LightningBolt])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                Resolve,
                ME.passes(),
                THEM.casts(Card::LightningBolt),
                Action::assert(Assertion::Decision {
                    player: P1,
                    kind: DecisionKind::Target,
                    candidates: 5,
                }),
            ]),
    ];
}
