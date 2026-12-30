// Generated from the card store by `just card header`: notes go below the end marker.
//! Siren's Call {U}
//! Instant
//!
//! Cast this spell only during an opponent's turn, before attackers are declared.
//! Creatures the active player controls attack this turn if able.
//! At the beginning of the next end step, destroy all non-Wall creatures that player controls that
//! didn't attack this turn. Ignore this effect for each creature the player didn't control
//! continuously since the beginning of the turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const MUST_ATTACK: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::MustAttack(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&ACTIVE_PLAYER),
    ]))),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::SirensCall
    .cast_only_if(&Condition::During {
        turn: Some(Players::EachOpponent),
        point: TurnPoint::BeforeStep(TurnStep::DeclareAttackers),
    })
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            change_rule(&MUST_ATTACK, Duration::EndOfTurn),
            delay_for_player(1, ACTIVE_PLAYER),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &destroy(permanents_controlled_by(
                &Players::ThatPlayer,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Subtype(Subtype::Wall)),
                    Filter::Not(&Filter::AttackedThisTurn),
                    Filter::Not(&Filter::CameUnderControlThisTurn),
                ]),
            )),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CALL: &str = Card::SirensCall;

    pub const SCENARIOS: &[Scenario] = &[
        // The tapped creature could not attack and is destroyed. The one that arrived after the
        // spell resolved was not controlled since the turn began, so it survives.
        Scenario::new("Siren's Call spares a creature that arrived after it resolved")
            .at(2, P1, TurnStep::PrecombatMain)
            .hand(P0, &[CALL])
            .battlefield(P0, &[Card::Island])
            .hand(P1, &[Prop::GreenCreature])
            .battlefield(P1, &[Card::Forest, Card::Forest, Card::Forest])
            .permanents(P1, &[Permanent::new(Prop::Vanilla).tapped()])
            .library(P0, &[Card::Island, Card::Island])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                THEM.passes(),
                ME.casts(CALL),
                THEM.casts(Prop::GreenCreature),
                advance_to(3, TurnStep::Upkeep),
                THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
                THEM.controls(Prop::GreenCreature, 1),
            ]),
        // Creatures that can attack have to, and survive having done so. A Wall is left alone.
        Scenario::new("Siren's Call makes creatures attack and spares Walls")
            .interaction(&[Card::WallOfBone])
            .at(2, P1, TurnStep::PrecombatMain)
            .hand(P0, &[CALL])
            .battlefield(P0, &[Card::Island])
            .battlefield(P1, &[Prop::Vanilla, Card::WallOfBone])
            .library(P0, &[Card::Island, Card::Island])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                ME.casts(CALL),
                advance_to(3, TurnStep::Upkeep),
                THEM.controls(Prop::Vanilla, 1),
                THEM.controls(Card::WallOfBone, 1),
                ME.life(18),
            ]),
    ];
}
