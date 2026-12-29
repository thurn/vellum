// Generated from the card store by `just card header`: notes go below the end marker.
//! Mass of Mysteries {W}{U}{B}{R}{G}
//! Legendary Creature — Elemental, 5/5
//!
//! First strike, vigilance, trample
//! At the beginning of combat on your turn, another target Elemental you control gains myriad until
//! end of turn. (Whenever it attacks, for each opponent other than defending player, you may create
//! a token copy that's tapped and attacking that player or a planeswalker they control. Exile the
//! tokens at end of combat.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MassOfMysteries
    .keywords(
        Keywords::FIRST_STRIKE
            .union(Keywords::TRAMPLE)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Subtype(Subtype::Elemental), yours()]),
                )
                .other(),
            )
            .effect(&modify(
                target(),
                &[Modification::grant(0)],
                Duration::EndOfTurn,
            )),
    ])
    .grants(&[Ability::myriad()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MASS: &str = Card::MassOfMysteries;
    const ELEMENTAL: &str = Card::AirElemental;
    const JACE: &str = Card::JaceBeleren;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("One opponent gets no myriad tokens")
            .seats(2)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[MASS, ELEMENTAL])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                Resolve,
                ME.passes(),
                ME.attacks_with(ELEMENTAL),
                ME.done_attacking(),
                Resolve,
                ME.controls(ELEMENTAL, 1),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(16),
            ]),
        Scenario::new("Three opponents get optional copies attacking a planeswalker or player and exiled at end of combat")
            .seats(4)
            .at(1, P0, TurnStep::PrecombatMain)
            .interaction(&[JACE, Card::LightningBolt])
            .battlefield(P0, &[MASS, ELEMENTAL, Card::Mountain])
            .hand(P0, &[Card::LightningBolt])
            .battlefield(P2, &[JACE])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                Resolve,
                ME.passes(),
                ME.attacks_with(ELEMENTAL),
                ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
                ME.done_attacking(),
                Resolve,
                // P2 and P3 are each offered an optional copy before attack targets are chosen.
                ME.yes(),
                ME.yes(),
                // P2 has Jace, so P0 chooses to have that copy attack Jace.
                ME.chooses(DecisionKind::AttackTarget, JACE),
                ME.attacking(ELEMENTAL, 3),
                ME.controls(ELEMENTAL, 3),
                advance_to(1, TurnStep::PostcombatMain),
                ME.controls(ELEMENTAL, 1),
                Player(P1).life(16),
                Player(P2).life(20),
                Player(P3).life(16),
                Player(P2).has(Zone::Graveyard, JACE, 1),
            ]),
        Scenario::new("Myriad copies can be declined per opponent")
            .seats(4)
            .at(1, P0, TurnStep::PrecombatMain)
            .interaction(&[Card::LightningBolt])
            .battlefield(P0, &[MASS, ELEMENTAL, Card::Mountain])
            .hand(P0, &[Card::LightningBolt])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                Resolve,
                ME.passes(),
                ME.attacks_with(ELEMENTAL),
                ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
                ME.done_attacking(),
                Resolve,
                ME.yes(),
                ME.no(),
                ME.attacking(ELEMENTAL, 2),
                ME.controls(ELEMENTAL, 2),
                advance_to(1, TurnStep::PostcombatMain),
                ME.controls(ELEMENTAL, 1),
                Player(P1).life(16),
                Player(P2).life(16),
                Player(P3).life(20),
            ]),
    ];
}
