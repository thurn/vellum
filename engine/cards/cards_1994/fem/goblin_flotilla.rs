// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Flotilla {2}{R}
//! Creature — Goblin, 2/2
//!
//! Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
//! At the beginning of each combat, unless you pay {R}, whenever this creature blocks or becomes
//! blocked by a creature this combat, that creature gains first strike until end of turn.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinFlotilla
    .keywords(Keywords::ISLANDWALK)
    .abilities(&[
        Ability::triggered(&Trigger::step(
            TurnStep::BeginningOfCombat,
            Players::EachPlayer,
        ))
        .effect(&unless_pays(&grant_trigger(1), you(), mana("{R}"))),
        Ability::triggered(
            &Trigger::blocks_or_becomes_blocked_by(&creature()).until(Duration::EndOfCombat),
        )
        .effect(&modify(
            Objects::TriggeredOn,
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FLOTILLA: &str = Card::GoblinFlotilla;
    const ASSAULT: &str = Card::RelentlessAssault;
    const TO_COMBAT: Action = advance_to(1, TurnStep::BeginningOfCombat);

    pub const SCENARIOS: &[Scenario] = &[
        // Unpaid, the ability triggers once for each blocker, and both strike first.
        Scenario::new("Goblin Flotilla gives each creature that blocks it first strike")
            .battlefield(P0, &[FLOTILLA])
            .battlefield(P1, &[Prop::Vanilla, Prop::GreenCreature])
            .actions(&[
                TO_COMBAT,
                Resolve,
                ME.passes(),
                ME.attacks_with(FLOTILLA),
                THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                ME.answers(
                    DecisionKind::TriggerOrder,
                    Pick::Trigger {
                        card: FLOTILLA,
                        ability: 1,
                    },
                ),
                advance_to(1, TurnStep::DeclareBlockers),
                stack(2),
                Resolve,
                Resolve,
                advance_to(1, TurnStep::EndOfCombat),
                ME.controls(FLOTILLA, 0),
                THEM.controls(Prop::Vanilla, 1),
                THEM.controls(Prop::GreenCreature, 1),
            ]),
        Scenario::new("Goblin Flotilla's controller pays and it blocks as usual")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[FLOTILLA, Card::Mountain])
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                Resolve,
                ME.yes(),
                ME.tapped(Card::Mountain, 1),
                THEM.attacks_with(Prop::GreenCreature),
                ME.chooses(DecisionKind::Blocker, FLOTILLA),
                advance_to(2, TurnStep::DeclareBlockers),
                stack(0),
                advance_to(2, TurnStep::EndOfCombat),
                ME.controls(FLOTILLA, 0),
                THEM.controls(Prop::GreenCreature, 0),
            ]),
        // The ability of the first combat, which nobody paid for, ended with that combat.
        Scenario::new("Goblin Flotilla's ability lasts one combat of the turn")
            .interaction(&[ASSAULT])
            .battlefield(
                P0,
                &[
                    FLOTILLA,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .battlefield(P1, &[Prop::GreenCreature])
            .hand(P0, &[ASSAULT])
            .actions(&[
                TO_COMBAT,
                Resolve,
                ME.no(),
                ME.attacks_with(FLOTILLA),
                THEM.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(18),
                ME.casts(ASSAULT),
                Resolve,
                TO_COMBAT,
                Resolve,
                ME.yes(),
                ME.attacks_with(FLOTILLA),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                advance_to(1, TurnStep::DeclareBlockers),
                stack(0),
                advance_to(1, TurnStep::PostcombatMain),
                ME.controls(FLOTILLA, 0),
                THEM.controls(Prop::GreenCreature, 0),
            ]),
    ];
}
