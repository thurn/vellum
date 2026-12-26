// Generated from the card store by `just card header`: notes go below the end marker.
//! Embereth Skyblazer {3}{R}
//! Creature — Human Knight, 4/3
//!
//! During your turn, this creature has flying.
//! Whenever this creature attacks, you may pay {2}{R}. If you do, creatures you control get +X/+0
//! until end of turn, where X is the number of opponents you have.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EmberethSkyblazer
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
        Ability::triggered(&Trigger::ATTACKS)
            .where_x()
            .effect(&sequence(&[
                may_pay(you(), mana("{2}{R}")),
                if_then(
                    if_you_do(),
                    &modify(
                        permanents(Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ])),
                        &[Modification::plus_pt_by(
                            &Amount::PlayersWho(Players::EachOpponent, &Condition::All(&[])),
                            &Amount::Fixed(0),
                        )],
                        Duration::EndOfTurn,
                    ),
                ),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
