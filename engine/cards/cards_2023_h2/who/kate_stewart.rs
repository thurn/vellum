// Generated from the card store by `just card header`: notes go below the end marker.
//! Kate Stewart {1}{U}{R}{W}
//! Legendary Creature — Human Scientist, 3/3
//!
//! Whenever you put one or more time counters on a permanent you control, create a 1/1 white
//! Soldier creature token.
//! Whenever Kate Stewart attacks, you may pay {8}. If you do, attacking creatures get +X/+X until
//! end of turn, where X is the number of time counters among permanents you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Kate Stewart
static SOLDIER: CardDef = Token::SoldierToken.card();

pub static CARD: CardDef = Printed::KateStewart
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::counters_put(
                    Some(CounterKind::Time),
                    vellum_card::Subject::A(Filter::Whose(&Players::You)),
                )
                .batched()
                .whose(Players::You)
            },
        )
        .effect(&create_tokens(you(), &SOLDIER, 1)),
        Ability::triggered(&Trigger::ATTACKS)
            .where_x()
            .effect(&sequence(&[
                may_pay(you(), mana("{8}")),
                if_then(
                    if_you_do(),
                    &modify(
                        permanents(Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Attacking,
                        ])),
                        &[Modification::plus_pt_by(
                            &Amount::Counters(
                                permanents_controlled_by(&Players::You, Filter::Any),
                                CounterKind::Time,
                            ),
                            &Amount::Counters(
                                permanents_controlled_by(&Players::You, Filter::Any),
                                CounterKind::Time,
                            ),
                        )],
                        Duration::EndOfTurn,
                    ),
                ),
            ])),
    ])
    .wordings(&[Wording::of(1).says_among()])
    .card()
    .creating(&[&SOLDIER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KATE: &str = Card::KateStewart;
    const BOMB: &str = Card::TimeBomb;
    const OVERLORD: &str = Card::OverlordOfTheMistmoors;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("only time counters you put on your permanents make a Soldier")
            .interaction(&[BOMB])
            .at(1, P0, TurnStep::PostcombatMain)
            .battlefield(P0, &[KATE, BOMB])
            .battlefield(P1, &[BOMB])
            .library(P0, &[Prop::Vanilla; 4])
            .library(P1, &[Prop::Vanilla; 4])
            .actions(&[
                advance_to(2, TurnStep::PrecombatMain),
                ME.controls(Token::SoldierToken.name, 0),
                advance_to(3, TurnStep::PrecombatMain),
                ME.controls(Token::SoldierToken.name, 1),
            ]),
        Scenario::new("four time counters put at once make one Soldier")
            .interaction(&[OVERLORD])
            .at(1, P0, TurnStep::PostcombatMain)
            .hand(P0, &[OVERLORD])
            .battlefield(
                P0,
                &[KATE, Card::Plains, Card::Plains, Card::Plains, Card::Plains],
            )
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: OVERLORD,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                ME.chooses(DecisionKind::TriggerOrder, KATE),
                advance_to(1, TurnStep::End),
                ME.controls(Token::SoldierToken.name, 1),
            ]),
        // A ruling: the last ability counts only time counters on permanents you control.
        Scenario::new("attackers grow by the time counters among your permanents alone")
            .interaction(&[BOMB])
            .permanents(P0, &[Permanent::new(BOMB).counters(CounterKind::Time, 2)])
            .permanents(P1, &[Permanent::new(BOMB).counters(CounterKind::Time, 3)])
            .battlefield(
                P0,
                &[
                    KATE,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(KATE),
                Resolve,
                ME.yes(),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(15),
            ]),
    ];
}
