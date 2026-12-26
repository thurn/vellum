// Generated from the card store by `just card header`: notes go below the end marker.
//! Lena, Selfless Champion {4}{W}{W}
//! Legendary Creature — Human Knight, 3/3
//!
//! When Lena enters, create a 1/1 white Soldier creature token for each nontoken creature you
//! control.
//! Sacrifice Lena: Creatures you control with power less than Lena's power gain indestructible
//! until end of turn.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Lena, Selfless Champion
static SOLDIER: CardDef = Token::SoldierToken.card();

pub static CARD: CardDef = Printed::LenaSelflessChampion
    .abilities(&[
        when_enters(&create_tokens_arriving(
            you(),
            &SOLDIER,
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Token),
                Filter::Whose(&Players::You),
            ]))),
            Arrival::NONE,
        )),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::stat(
                    Stat::Power,
                    Comparison::LessThan,
                    StatValue::Amount(&Amount::Power(Objects::This)),
                ),
            ])),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .card()
    .creating(&[&SOLDIER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Sacrificed Lena gives only creatures with less than 3 power indestructible",
    )
    .interaction(&[Card::SavannahLions, Card::HillGiant, Card::DayOfJudgment])
    .battlefield(
        P0,
        &[
            Card::LenaSelflessChampion,
            Card::SavannahLions,
            Card::HillGiant,
            Card::Plains,
            Card::Plains,
            Card::Plains,
            Card::Plains,
        ],
    )
    .hand(P0, &[Card::DayOfJudgment])
    .actions(&[
        ME.activates(Card::LenaSelflessChampion, 1),
        Resolve,
        ME.casts(Card::DayOfJudgment),
        Resolve,
        ME.controls(Card::SavannahLions, 1),
        ME.controls(Card::HillGiant, 0),
    ])];
}
