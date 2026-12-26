// Generated from the card store by `just card header`: notes go below the end marker.
//! Hixus, Prison Warden {3}{W}{W}
//! Legendary Creature — Human Soldier, 4/4
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! Whenever a creature deals combat damage to you, if Hixus entered this turn, exile that creature
//! until Hixus leaves the battlefield. (That creature returns under its owner's control.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::HixusPrisonWarden
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::deals_damage_to(
        Subject::A(Filter::Types(Types::CREATURE)),
        Players::You,
        true,
    ))
    .only_if(&Condition::EnteredThisTurn(this()))
    .effect(&exile_until_this_leaves(that_card()))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HIXUS: &str = Card::HixusPrisonWarden;
    const MURDER: &str = Card::Murder;
    /// A 3/3 and a 2/2 that attack.
    const GIANT: &str = Card::HillGiant;
    const BEARS: &str = Card::GrizzlyBears;
    const CLOUDSHIFT: &str = Card::Cloudshift;

    /// Player 1 attacks player 0, who can cast Hixus and then Murder.
    const ATTACKED: Scenario = Scenario::setup()
        .interaction(&[MURDER])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
            ],
        )
        .battlefield(P1, &[GIANT, BEARS, Card::Plains])
        .hand(P0, &[HIXUS, MURDER]);

    pub const SCENARIOS: &[Scenario] = &[
        ATTACKED
            .titled("each creature that damaged you is exiled until Hixus leaves")
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                ME.casts(HIXUS),
                Resolve,
                THEM.passes(),
                ME.passes(),
                THEM.attacks_with(GIANT),
                THEM.attacks_with(BEARS),
                ME.passes(),
                ME.answers(DecisionKind::Blocker, Pick::Done),
                ME.passes(),
                ME.chooses(DecisionKind::TriggerOrder, HIXUS),
                ME.life(15),
                stack(2),
                Resolve,
                Resolve,
                THEM.has(Zone::Exile, GIANT, 1),
                THEM.has(Zone::Exile, BEARS, 1),
                THEM.passes(),
                // Hixus is the only creature left to target.
                ME.casts(MURDER),
                ME.has(Zone::Graveyard, HIXUS, 1),
                THEM.controls(GIANT, 1),
                THEM.controls(BEARS, 1),
            ]),
        ATTACKED
            .titled("if Hixus leaves before the ability resolves nothing is exiled")
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                ME.casts(HIXUS),
                Resolve,
                THEM.passes(),
                ME.passes(),
                THEM.attacks_with(GIANT),
                THEM.done_attacking(),
                ME.passes(),
                ME.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(2, TurnStep::CombatDamage),
                stack(1),
                THEM.passes(),
                ME.casts(MURDER),
                ME.targets(HIXUS),
                Resolve,
                ME.has(Zone::Graveyard, HIXUS, 1),
                stack(0),
                THEM.controls(GIANT, 1),
            ]),
        ATTACKED
            .titled("a creature that left and returned before the ability resolves stays")
            .interaction(&[CLOUDSHIFT])
            .hand(P0, &[HIXUS])
            .hand(P1, &[CLOUDSHIFT])
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                ME.casts(HIXUS),
                Resolve,
                THEM.passes(),
                THEM.attacks_with(GIANT),
                THEM.done_attacking(),
                THEM.passes(),
                ME.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(2, TurnStep::CombatDamage),
                stack(1),
                THEM.casts(CLOUDSHIFT),
                THEM.targets(GIANT),
                Resolve,
                Resolve,
                stack(0),
                THEM.controls(GIANT, 1),
            ]),
        Scenario::new("Hixus does nothing on a turn after the one it entered in")
            // The setup puts Hixus there on the turn before.
            .at(1, P0, TurnStep::PostcombatMain)
            .battlefield(P0, &[HIXUS])
            .battlefield(P1, &[GIANT])
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(GIANT),
                ME.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(2, TurnStep::CombatDamage),
                ME.life(17),
                stack(0),
                THEM.controls(GIANT, 1),
            ]),
    ];
}
