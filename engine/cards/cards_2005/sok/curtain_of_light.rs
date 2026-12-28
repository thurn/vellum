// Generated from the card store by `just card header`: notes go below the end marker.
//! Curtain of Light {1}{W}
//! Instant
//!
//! Cast this spell only during combat after blockers are declared.
//! Target unblocked attacking creature becomes blocked. (This spell works on creatures that can't
//! be blocked.)
//! Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CurtainOfLight
    .cast_only_if(&Condition::All(&[
        Condition::During {
            turn: None,
            point: TurnPoint::Phase(TurnPhase::Combat),
        },
        Condition::Not(&Condition::During {
            turn: None,
            point: TurnPoint::BeforeStep(TurnStep::DeclareBlockers),
        }),
    ]))
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Unblocked]),
        ))
        .effect(&sequence(&[become_blocked(target()), draw(you(), 1)]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HERO: &str = Card::BenalishHero;

    /// Blocking one member of a band by an effect blocks the whole band, so neither deals damage
    /// to the player.
    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Curtain of Light on one member of a band blocks the whole band")
                .interaction(&[HERO])
                .battlefield(P0, &[HERO, Prop::Vanilla, Card::Plains, Card::Plains])
                .hand(P0, &[Card::CurtainOfLight])
                .library(P0, &[Card::Island])
                .actions(&[
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.answers(
                        DecisionKind::Attacker,
                        Pick::Band {
                            card: HERO,
                            first: None,
                        },
                    ),
                    ME.answers(
                        DecisionKind::Attacker,
                        Pick::Band {
                            card: Prop::Vanilla,
                            first: Some(HERO),
                        },
                    ),
                    advance_to(1, TurnStep::DeclareBlockers),
                    ME.casts(Card::CurtainOfLight),
                    ME.targets(Prop::Vanilla),
                    advance_to(1, TurnStep::EndOfCombat),
                    THEM.life(20),
                    ME.has_cards(Zone::Hand, 1),
                ]),
        ];
}
