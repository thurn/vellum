// Generated from the card store by `just card header`: notes go below the end marker.
//! Sanguine Spy {2}{B}
//! Creature — Vampire Rogue, 2/3
//!
//! Menace, lifelink
//! {1}, Sacrifice another creature: Surveil 1. (Look at the top card of your library. You may put
//! that card into your graveyard.)
//! At the beginning of your end step, if there are five or more mana values among cards in your
//! graveyard, you may pay 2 life. If you do, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const GRAVEYARD: Objects = cards_in(Zone::Graveyard, &Players::You, Filter::Any);

pub static CARD: CardDef = Printed::SanguineSpy
    .keywords(Keywords::LIFELINK.union(Keywords::MENACE))
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::sacrifice_another(Filter::Types(Types::CREATURE))],
        ))
        .effect(&surveil(you(), 1)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Distinct(Quality::ManaValue, &GRAVEYARD),
                Comparison::AtLeast,
                Amount::Fixed(5),
            ))
            .effect(&sequence(&[
                may_pay_cost(you(), Cost::of_parts(&[CostPart::Life(2)])),
                if_then(if_you_do(), &draw(you(), 1)),
            ])),
    ])
    .card();
