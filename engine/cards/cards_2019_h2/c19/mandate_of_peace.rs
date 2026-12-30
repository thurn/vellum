// Generated from the card store by `just card header`: notes go below the end marker.
//! Mandate of Peace {1}{W}
//! Instant
//!
//! Cast this spell only during combat.
//! Your opponents can't cast spells this turn.
//! End the combat phase. (Remove all attackers and blockers from combat. Exile all spells and
//! abilities from the stack, including this spell.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MandateOfPeace
    .cast_only_if(&Condition::During {
        turn: None,
        point: TurnPoint::Phase(TurnPhase::Combat),
    })
    .abilities(&[Ability::spell().effect(&sequence(&[
        change_rule(
            &RuleChange {
                players: Players::EachOpponent,
                what: Governed::CastSpells(Filter::Any),
                when: When::Never,
            },
            Duration::EndOfTurn,
        ),
        Effect::Keyword(&KeywordEffect::Combat(CombatEffect::EndCombatPhase)),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD_NAME: &str = Card::MandateOfPeace;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Mandate of Peace removes the attackers and exiles itself")
                .at(2, P1, TurnStep::BeginningOfCombat)
                .hand(P0, &[CARD_NAME])
                .battlefield(P0, &[Card::Plains, Card::Plains])
                .battlefield(P1, &[Prop::Vanilla])
                .actions(&[
                    ME.passes(),
                    THEM.attacks_with(Prop::Vanilla),
                    ME.casts(CARD_NAME),
                    THEM.attacking(Prop::Vanilla, 0),
                    ME.has(Zone::Exile, CARD_NAME, 1),
                    advance_to(2, TurnStep::PostcombatMain),
                    ME.life(20),
                ]),
        ];
}
