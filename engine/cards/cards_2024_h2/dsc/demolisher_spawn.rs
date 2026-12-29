// Generated from the card store by `just card header`: notes go below the end marker.
//! Demolisher Spawn {5}{G}{G}
//! Enchantment Creature — Horror, 7/7
//!
//! Trample, haste
//! Delirium — Whenever this creature attacks, if there are four or more card types among cards in
//! your graveyard, other attacking creatures get +4/+4 until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DemolisherSpawn
    .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .only_if(&Condition::Compare(
            Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
            Comparison::AtLeast,
            Amount::Fixed(4),
        ))
        .effect(&modify(
            Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
            ]))),
            &[Modification::ModifyPt(4, 4)],
            Duration::EndOfTurn,
        ))])
    .flavor_words(&[FlavorWord::new(0, "Delirium")])
    .card();
