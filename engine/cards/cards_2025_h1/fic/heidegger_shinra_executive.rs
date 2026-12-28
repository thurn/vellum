// Generated from the card store by `just card header`: notes go below the end marker.
//! Heidegger, Shinra Executive {3}{W}
//! Legendary Creature — Human Soldier, 3/3
//!
//! At the beginning of combat on your turn, target creature you control gets +X/+0 until end of
//! turn, where X is the number of Soldiers you control.
//! At the beginning of your end step, create a number of 1/1 white Soldier creature tokens equal to
//! the number of opponents who control more creatures than you.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SOLDIER: CardDef = Token::SoldierToken.card();

const YOUR_SOLDIERS: Objects = permanents(Filter::All(&[
    Filter::Subtype(Subtype::Soldier),
    Filter::Whose(&Players::You),
]));

/// "The number of opponents who control more creatures than you."
const OPPONENTS_AHEAD: Amount = Amount::PlayersWithMore(
    Players::EachOpponent,
    &Amount::Count(&permanents(creature_you_control())),
);

pub static CARD: CardDef = Printed::HeideggerShinraExecutive
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .where_x()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                creature_you_control(),
            ))
            .effect(&modify(
                target(),
                &[Modification::plus_pt_by(
                    &Amount::Count(&YOUR_SOLDIERS),
                    &Amount::Fixed(0),
                )],
                Duration::EndOfTurn,
            )),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(
            &create_tokens_arriving(you(), &SOLDIER, OPPONENTS_AHEAD, Arrival::NONE),
        ),
    ])
    .card()
    .creating(&[&SOLDIER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HEIDEGGER: &str = Card::HeideggerShinraExecutive;

    pub const SCENARIOS: &[Scenario] = &[
        // One opponent controls three creatures and the other two, against Heidegger alone.
        Scenario::new("A Soldier comes for each opponent who controls more creatures")
            .seats(3)
            .battlefield(P0, &[HEIDEGGER])
            .battlefield(P1, &[Prop::Vanilla, Prop::Vanilla, Prop::Vanilla])
            .battlefield(P2, &[Prop::Vanilla, Prop::Vanilla])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                Resolve,
                ME.pt(HEIDEGGER, 4, 3),
                ME.passes(),
                ME.done_attacking(),
                advance_to(1, TurnStep::End),
                stack(1),
                Resolve,
                ME.controls(Token::SoldierToken.name, 2),
            ]),
        // A tie is not more.
        Scenario::new("An opponent with as many creatures gives no Soldier")
            .seats(3)
            .battlefield(P0, &[HEIDEGGER])
            .battlefield(P1, &[Prop::Vanilla])
            .battlefield(P2, &[Prop::Vanilla, Prop::Vanilla])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                Resolve,
                ME.passes(),
                ME.done_attacking(),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.controls(Token::SoldierToken.name, 1),
            ]),
    ];
}
