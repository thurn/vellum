// Generated from the card store by `just card header`: notes go below the end marker.
//! Jyoti, Moag Ancient {2}{G}{U}
//! Legendary Creature — Elemental, 2/4
//!
//! When Jyoti enters, create a 1/1 green Forest Dryad land creature token for each time you've cast
//! your commander from the command zone this game. (They're affected by summoning sickness.)
//! At the beginning of each combat, land creatures you control get +X/+X until end of turn, where X
//! is Jyoti's power.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static FOREST_DRYAD: CardDef = Token::ForestDryadToken.card();

const LAND_CREATURES: Filter = Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
]);

pub static CARD: CardDef = Printed::JyotiMoagAncient
    .abilities(&[
        when_enters(&create_tokens_arriving(
            you(),
            &FOREST_DRYAD,
            Amount::CommanderCasts(you()),
            Arrival::NONE,
        )),
        Ability::triggered(&Trigger::step(
            TurnStep::BeginningOfCombat,
            Players::EachPlayer,
        ))
        .where_x()
        .effect(&modify(
            permanents(LAND_CREATURES),
            &[Modification::plus_pt_by(
                &Amount::Power(Objects::This),
                &Amount::Power(Objects::This),
            )],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&FOREST_DRYAD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const JYOTI: &str = Card::JyotiMoagAncient;
    const DRYAD: &str = "Forest Dryad Token";

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Two commander casts make two Dryads, which combat pumps by 2")
                .seats(3)
                .format(GameFormat::Commander)
                .command_zone(P0, &[Prop::Vanilla])
                .command_zone(P1, &[Prop::Flier])
                .command_zone(P2, &[Prop::GreenCreature])
                .commander(P0, Prop::Vanilla)
                .commander_casts(P0, 2)
                .battlefield(
                    P0,
                    &[Card::Forest, Card::Forest, Card::Island, Card::Island],
                )
                .hand(P0, &[JYOTI])
                .actions(&[
                    ME.casts(JYOTI),
                    Resolve,
                    Resolve,
                    ME.controls(DRYAD, 2),
                    ME.token_pt(DRYAD, 1, 1),
                ]),
        ];
}
