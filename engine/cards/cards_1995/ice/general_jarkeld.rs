// Generated from the card store by `just card header`: notes go below the end marker.
//! General Jarkeld {3}{W}
//! Legendary Creature — Human Soldier, 1/2
//!
//! {T}: Choose two target blocked attacking creatures. If each of those creatures could be blocked
//! by all creatures that the other is blocked by, each creature that's blocking exactly one of
//! those attacking creatures stops blocking it and is blocking the other attacking creature.
//! Activate only during the declare blockers step.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::KeywordEffect;

static DECLARE_BLOCKERS: Condition = Condition::During {
    turn: None,
    point: TurnPoint::Step(TurnStep::DeclareBlockers),
};

pub static CARD: CardDef = Printed::GeneralJarkeld
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::exactly(
            2,
            TargetKind::Permanent,
            Filter::All(&[Filter::Blocked, Filter::Attacking, creature()]),
        ))
        .only_if(&DECLARE_BLOCKERS)
        .effect(&Effect::Keyword(&KeywordEffect::Combat(
            CombatEffect::ExchangeBlockers(target()),
        )))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const JARKELD: &str = Card::GeneralJarkeld;
    const BIG: &str = Prop::GreenWhiteCreature;
    const SMALL: &str = Prop::Vanilla;

    /// Player 1 attacks with a 3/3 and a 2/1.
    const fn attacked(name: &'static str, mine: &'static [&'static str]) -> Scenario {
        Scenario::new(name)
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, mine)
            .battlefield(P1, &[BIG, SMALL])
    }

    const TO_COMBAT: Action = advance_to(2, TurnStep::BeginningOfCombat);
    const TO_BLOCKS: Action = advance_to(2, TurnStep::DeclareBlockers);

    pub const SCENARIOS: &[Scenario] = &[
        // The 0/2 and the 2/2 change places, so the 2/2 kills the 2/1, which lives otherwise.
        attacked(
            "General Jarkeld exchanges the blockers of two attackers",
            &[JARKELD, Prop::ColorlessCreature, Prop::GreenCreature],
        )
        .actions(&[
            TO_COMBAT,
            THEM.passes(),
            THEM.attacks_with(BIG),
            THEM.attacks_with(SMALL),
            ME.chooses(DecisionKind::Blocker, Prop::ColorlessCreature),
            ME.chooses(DecisionKind::BlockTarget, SMALL),
            ME.chooses(DecisionKind::Blocker, Prop::GreenCreature),
            ME.chooses(DecisionKind::BlockTarget, BIG),
            ME.answers(DecisionKind::Blocker, Pick::Done),
            TO_BLOCKS,
            THEM.passes(),
            ME.activates(JARKELD, 0),
            ME.targets(BIG),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(20),
            ME.controls(Prop::ColorlessCreature, 0),
            ME.controls(Prop::GreenCreature, 0),
            THEM.controls(SMALL, 0),
            THEM.controls(BIG, 1),
        ]),
        attacked(
            "General Jarkeld exchanges two blockers for one",
            &[JARKELD, Prop::ColorlessCreature, Prop::GreenCreature, BIG],
        )
        .actions(&[
            TO_COMBAT,
            THEM.passes(),
            THEM.attacks_with(BIG),
            THEM.attacks_with(SMALL),
            ME.chooses(DecisionKind::Blocker, Prop::ColorlessCreature),
            ME.chooses(DecisionKind::BlockTarget, SMALL),
            ME.chooses(DecisionKind::Blocker, BIG),
            ME.chooses(DecisionKind::BlockTarget, SMALL),
            ME.chooses(DecisionKind::Blocker, Prop::GreenCreature),
            ME.chooses(DecisionKind::BlockTarget, BIG),
            ME.answers(DecisionKind::Blocker, Pick::Done),
            TO_BLOCKS,
            THEM.passes(),
            ME.activates(JARKELD, 0),
            ME.targets(BIG),
            THEM.answers(DecisionKind::DamageDivision, Pick::Done),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(20),
            THEM.controls(SMALL, 0),
            THEM.controls(BIG, 0),
        ]),
        // The 2/2 can't block the 3/1 flier, so nothing moves and the flier lives.
        Scenario::new("General Jarkeld moves no blocker if one of them could not block")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[JARKELD, Prop::ColorlessCreature, Prop::GreenCreature])
            .battlefield(P1, &[Prop::Flier, SMALL])
            .actions(&[
                TO_COMBAT,
                THEM.passes(),
                THEM.attacks_with(Prop::Flier),
                THEM.attacks_with(SMALL),
                ME.chooses(DecisionKind::Blocker, Prop::ColorlessCreature),
                ME.chooses(DecisionKind::BlockTarget, Prop::Flier),
                ME.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                ME.answers(DecisionKind::Blocker, Pick::Done),
                TO_BLOCKS,
                THEM.passes(),
                ME.activates(JARKELD, 0),
                ME.targets(Prop::Flier),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(20),
                THEM.controls(Prop::Flier, 1),
                THEM.controls(SMALL, 0),
            ]),
        // See CR 509.1h: the 3/3 stays blocked, with no creature left that blocks it.
        attacked(
            "an attacker that General Jarkeld leaves without a blocker stays blocked",
            &[JARKELD, Prop::ColorlessCreature, Prop::GreenCreature],
        )
        .battlefield(P1, &[BIG, SMALL, Card::Island, Card::Island, Card::Island])
        .hand(P1, &[Prop::Removal])
        .actions(&[
            TO_COMBAT,
            THEM.passes(),
            THEM.attacks_with(BIG),
            THEM.attacks_with(SMALL),
            THEM.passes(),
            ME.chooses(DecisionKind::Blocker, Prop::ColorlessCreature),
            ME.chooses(DecisionKind::BlockTarget, SMALL),
            ME.chooses(DecisionKind::Blocker, Prop::GreenCreature),
            ME.chooses(DecisionKind::BlockTarget, BIG),
            ME.answers(DecisionKind::Blocker, Pick::Done),
            TO_BLOCKS,
            THEM.casts(Prop::Removal),
            THEM.targets(Prop::ColorlessCreature),
            Resolve,
            THEM.passes(),
            ME.activates(JARKELD, 0),
            ME.targets(BIG),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(20),
            ME.controls(Prop::GreenCreature, 0),
            THEM.controls(SMALL, 0),
            THEM.controls(BIG, 1),
        ]),
    ];
}
