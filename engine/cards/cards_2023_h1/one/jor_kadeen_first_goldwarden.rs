// Generated from the card store by `just card header`: notes go below the end marker.
//! Jor Kadeen, First Goldwarden {R}{W}
//! Legendary Creature — Human Rebel, 2/2
//!
//! Trample
//! Whenever Jor Kadeen attacks, it gets +X/+X until end of turn, where X is the number of equipped
//! creatures you control. Then if Jor Kadeen's power is 4 or greater, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JorKadeenFirstGoldwarden
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .where_x()
        .effect(&sequence(&[
            modify(
                this(),
                &[Modification::plus_pt_by(
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::Equipped,
                    ]))),
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::Equipped,
                    ]))),
                )],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::Compare(
                    Amount::Power(Objects::This),
                    Comparison::AtLeast,
                    Amount::Fixed(4),
                ),
                &draw(you(), 1),
            ),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::StopThen])
        .refers(&[(1, Reference::It), (2, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
