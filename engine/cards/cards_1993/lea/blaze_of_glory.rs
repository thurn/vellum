// Generated from the card store by `just card header`: notes go below the end marker.
//! Blaze of Glory {W}
//! Instant
//!
//! Cast this spell only during combat before blockers are declared.
//! Target creature defending player controls can block any number of creatures this turn. It blocks
//! each attacking creature this turn if able.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlazeOfGlory
    .cast_only_if(&during(
        None,
        TurnPoint::InPhaseBefore(TurnStep::DeclareBlockers),
    ))
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Whose(&DEFENDING_PLAYERS),
        ])))
        .effect(&sequence(&[
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BlockAnyNumber(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BlocksIfAble {
                        blockers: target(),
                        attackers: permanents(Filter::Attacking),
                    },
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TWO_ATTACKERS: &[&str] = &[Prop::GreenWhiteCreature, Prop::Vanilla, Card::Plains];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Blaze of Glory has the creature block each attacker")
            .battlefield(P0, TWO_ATTACKERS)
            .battlefield(P1, &[Prop::GreenCreature])
            .hand(P0, &[Card::BlazeOfGlory])
            .actions(&[
                ME.passes(),
                ME.attacks_with(Prop::GreenWhiteCreature),
                ME.attacks_with(Prop::Vanilla),
                ME.casts(Card::BlazeOfGlory),
                Resolve,
                ME.passes(),
                // It has to block both, and says which first.
                THEM.chooses(DecisionKind::BlockTarget, Prop::Vanilla),
                THEM.answers(DecisionKind::DamageDivision, Pick::Done),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
            ]),
        // Its 2004-10-04 ruling: the creature gains no way to block what it couldn't.
        Scenario::new("Blaze of Glory doesn't let a creature block one with flying")
            .battlefield(P0, &[Prop::Flier, Prop::Vanilla, Card::Plains])
            .battlefield(P1, &[Prop::GreenCreature])
            .hand(P0, &[Card::BlazeOfGlory])
            .actions(&[
                ME.passes(),
                ME.attacks_with(Prop::Flier),
                ME.attacks_with(Prop::Vanilla),
                ME.casts(Card::BlazeOfGlory),
                Resolve,
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(17),
            ]),
    ];
}
