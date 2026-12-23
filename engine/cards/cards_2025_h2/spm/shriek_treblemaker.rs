// Generated from the card store by `just card header`: notes go below the end marker.
//! Shriek, Treblemaker {2}{B/R}
//! Legendary Creature — Mutant Villain, 2/3
//!
//! At the beginning of your first main phase, you may discard a card. When you do, target creature
//! can't block this turn.
//! Sonic Blast — Whenever a creature an opponent controls dies, Shriek deals 1 damage to that
//! player.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShriekTreblemaker
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You)).effect(
            &sequence(&[may(you(), &discard(you(), 1)), reflexive(Condition::Did, 1)]),
        ),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::creature())
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            )),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Dies,
            vellum_card::Subject::A(Filter::All(&[
                creature(),
                Filter::Whose(&Players::EachOpponent),
            ])),
        ))
        .effect(&deal_damage_to(controller_of(Objects::TriggeredOn), 1)),
    ])
    .flavor_words(&[FlavorWord::new(2, "Sonic Blast")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SHRIEK: &str = Card::ShriekTreblemaker;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "discarding a card keeps the target from blocking and leaves its controller's other creature free",
    )
    .battlefield(P0, &[SHRIEK, Prop::Vanilla])
    .battlefield(P1, &[Prop::Vanilla, Prop::Flier])
    .hand(P0, &[Card::Swamp])
    .library(P0, &[Card::Island, Card::Island])
    .at(2, P1, TurnStep::PostcombatMain)
    .actions(&[
        advance_to(3, TurnStep::PrecombatMain),
        Resolve,
        ME.yes(),
        ME.picks(Card::Swamp),
        ME.targets(Prop::Flier),
        Resolve,
        advance_to(3, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(SHRIEK),
        ME.done_attacking(),
        THEM.deciding(DecisionKind::Blocker, 2),
        THEM.answers(DecisionKind::Blocker, Pick::Done),
        advance_to(3, TurnStep::EndOfCombat),
        THEM.life(18),
    ])];
}
