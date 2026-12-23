// Generated from the card store by `just card header`: notes go below the end marker.
//! Phoenix Fleet Airship {2}{B}{B}
//! Artifact — Vehicle, 4/4
//!
//! Flying
//! At the beginning of your end step, if you sacrificed a permanent this turn, create a token
//! that's a copy of this Vehicle.
//! As long as you control eight or more permanents named Phoenix Fleet Airship, this Vehicle is an
//! artifact creature.
//! Crew 1
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
const SACRIFICED: Condition = Condition::Compare(
    Amount::Tally(Players::You, Tally::PermanentsSacrificed, Span::ThisTurn),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::PhoenixFleetAirship
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&SACRIFICED)
            .effect(&create_copy(you(), this())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Named(Card::PhoenixFleetAirship),
                    Filter::Whose(&Players::You),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(8),
            )),
            modifications: &[Modification::AddTypes(Types::CREATURE)],
        }),
        Ability::crew(1),
    ])
    .card();
