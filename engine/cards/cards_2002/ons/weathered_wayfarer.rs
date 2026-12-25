// Generated from the card store by `just card header`: notes go below the end marker.
//! Weathered Wayfarer {W}
//! Creature — Human Nomad Cleric, 1/1
//!
//! {W}, {T}: Search your library for a land card, reveal it, put it into your hand, then shuffle.
//! Activate only if an opponent controls more lands than you.
// End of the generated card header.
// Provisional (unread 3ce51903f2b7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WeatheredWayfarer
    .abilities(
        &[Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .only_if(&Condition::Compare(
                Amount::Most(
                    Players::EachOpponent,
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Whose(&Players::You),
                    ]))),
                ),
                Comparison::MoreThan,
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                ]))),
            ))
            .effect(&search(
                you(),
                Filter::Types(Types::LAND),
                Found::RevealToHand,
            ))],
    )
    .card();
