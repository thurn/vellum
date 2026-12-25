// Generated from the card store by `just card header`: notes go below the end marker.
//! Old Flitterfang {4}{B}
//! Legendary Creature — Rat Faerie, 3/4
//!
//! Flying
//! At the beginning of each end step, if a creature died this turn, create a Food token. (It's an
//! artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
//! {2}{B}, Sacrifice another creature or artifact: Old Flitterfang gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread a499ac64aeea, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::OldFlitterfang
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&create_tokens(you(), &FOOD, 1)),
        Ability::activated(Cost::of(
            mana("{2}{B}"),
            &[CostPart::sacrifice_another(Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ARTIFACT),
            ]))],
        ))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&FOOD]);
