// Generated from the card store by `just card header`: notes go below the end marker.
//! Holga, Relentless Rager {4}{R}{R}
//! Legendary Creature — Human Barbarian, 4/6
//!
//! Haste
//! Holga, Relentless Rager must be blocked if able.
//! Whenever Holga attacks, each creature you control attacking a player gets +1/+0 until end of
//! turn for each creature that player controls.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The creatures that the player this creature is attacking controls.
static DEFENDERS_CREATURES: Amount = Amount::Count(&permanents_controlled_by(
    &Players::DEFENDING_PLAYER_OF_EACH,
    Filter::Types(Types::CREATURE),
));

pub static CARD: CardDef = Printed::HolgaRelentlessRager
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustBeBlocked(Objects::This),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::ATTACKS).effect(&for_each_object(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::AttackingPlayer(&Players::EachPlayer),
            ])),
            &modify(
                Objects::Each,
                &[Modification::plus_pt_by(
                    &DEFENDERS_CREATURES,
                    &Amount::Fixed(0),
                )],
                Duration::EndOfTurn,
            ),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const fn at(attacker: Player, defender: Player) -> Action {
        attacker.answers(
            DecisionKind::AttackTarget,
            Pick::Player {
                player: defender.seat(),
            },
        )
    }

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Each attacker counts the creatures of the player it is attacking")
                .seats(3)
                .battlefield(P0, &[Card::HolgaRelentlessRager, Card::GrizzlyBears])
                .battlefield(P1, &[Card::EliteVanguard])
                .battlefield(P2, &[Card::HillGiant, Card::Ornithopter])
                .actions(&[
                    ME.attacks_with(Card::HolgaRelentlessRager),
                    at(ME, THEM),
                    ME.attacks_with(Card::GrizzlyBears),
                    at(ME, Player(P2)),
                    Resolve,
                    ME.pt(Card::HolgaRelentlessRager, 5, 6),
                    ME.pt(Card::GrizzlyBears, 4, 2),
                ]),
        ];
}
