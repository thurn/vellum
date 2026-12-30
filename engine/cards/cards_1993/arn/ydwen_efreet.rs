// Generated from the card store by `just card header`: notes go below the end marker.
//! Ydwen Efreet {R}{R}{R}
//! Creature — Efreet, 3/6
//!
//! Whenever this creature blocks, flip a coin. If you lose the flip, remove this creature from
//! combat and it can't block this turn. Creatures it was blocking that had become blocked by only
//! this creature this combat become unblocked.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YdwenEfreet
    .abilities(&[Ability::triggered(&Trigger::BLOCKS).effect(&sequence(&[
        flip_coin(you()),
        if_then(
            if_you_lose_the_flip(),
            &sequence(&[
                Effect::Keyword(&KeywordEffect::Combat(
                    CombatEffect::RemoveFromCombatUnblocking(this()),
                )),
                Effect::ChangeRule {
                    rule: &RuleChange {
                        players: Players::You,
                        what: Governed::Block(Objects::This),
                        when: When::Never,
                    },
                    duration: Duration::EndOfTurn,
                },
            ]),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const YDWEN: &str = Card::YdwenEfreet;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Losing the flip unblocks the attacker that only Ydwen Efreet blocked")
            .seed(2)
            .battlefield(P0, &[Prop::GreenCreature])
            .battlefield(P1, &[YDWEN])
            .actions(&[
                ME.attacks_with(Prop::GreenCreature),
                THEM.chooses(DecisionKind::Blocker, YDWEN),
                Resolve,
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(18),
                ME.controls(Prop::GreenCreature, 1),
            ]),
        Scenario::new("Winning the flip changes nothing")
            .seed(1)
            .battlefield(P0, &[Prop::GreenCreature])
            .battlefield(P1, &[YDWEN])
            .actions(&[
                ME.attacks_with(Prop::GreenCreature),
                THEM.chooses(DecisionKind::Blocker, YDWEN),
                Resolve,
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
                ME.controls(Prop::GreenCreature, 0),
            ]),
        Scenario::new("An attacker that another creature blocked too stays blocked")
            .seed(2)
            .battlefield(P0, &[Prop::GreenCreature])
            .battlefield(P1, &[YDWEN, Prop::ColorlessCreature])
            .actions(&[
                ME.attacks_with(Prop::GreenCreature),
                THEM.chooses(DecisionKind::Blocker, YDWEN),
                THEM.chooses(DecisionKind::Blocker, Prop::ColorlessCreature),
                Resolve,
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
                ME.controls(Prop::GreenCreature, 1),
            ]),
    ];
}
