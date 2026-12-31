// Generated from the card store by `just card header`: notes go below the end marker.
//! Maddening Imp {2}{B}
//! Creature — Imp, 1/1
//!
//! Flying
//! {T}: Non-Wall creatures the active player controls attack this turn if able. At the beginning of
//! the next end step, destroy each of those creatures that didn't attack this turn. Activate only
//! during an opponent's turn and only before combat.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Non-Wall creatures the active player controls".
const THOSE_CREATURES: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Not(&Filter::Subtype(Subtype::Wall)),
    Filter::Whose(&ACTIVE_PLAYER),
]);

const MUST_ATTACK: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::MustAttack(permanents(THOSE_CREATURES)),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::MaddeningImp
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::TAP)
            .only_if(&during(
                Some(Players::EachOpponent),
                TurnPoint::BeforeStep(TurnStep::BeginningOfCombat),
            ))
            .effect(&sequence(&[
                change_rule(&MUST_ATTACK, Duration::EndOfTurn),
                delay_with(1, permanents(THOSE_CREATURES)),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &destroy(Objects::Matching(
                &carried_object(),
                Filter::Not(&Filter::AttackedThisTurn),
            )),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const IMP: &str = Card::MaddeningImp;
    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] = &[
        // A tapped creature is destroyed and an attacker is not. A Wall is not one of "those
        // creatures", nor is a creature that arrives after the ability has resolved.
        Scenario::new("Maddening Imp destroys only those creatures that didn't attack")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[IMP])
            .permanents(
                P1,
                &[
                    Permanent::new(Prop::Vanilla).tapped(),
                    Permanent::new(BEARS),
                    Permanent::new(Card::WallOfStone),
                    Permanent::new(Card::Forest),
                    Permanent::new(Card::Forest),
                ],
            )
            .hand(P1, &[BEARS])
            .library(P0, &[Card::Island, Card::Island])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                THEM.passes(),
                ME.activates(IMP, 0),
                THEM.casts(BEARS),
                advance_to(3, TurnStep::Upkeep),
                THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
                THEM.has(Zone::Graveyard, BEARS, 0),
                THEM.controls(BEARS, 2),
                THEM.controls(Card::WallOfStone, 1),
                ME.life(18),
            ]),
    ];
}
