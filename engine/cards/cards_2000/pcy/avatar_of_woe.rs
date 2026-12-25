// Generated from the card store by `just card header`: notes go below the end marker.
//! Avatar of Woe {6}{B}{B}
//! Creature — Avatar, 6/5
//!
//! If there are ten or more creature cards total in all graveyards, this spell costs {6} less to
//! cast.
//! Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
//! {T}: Destroy target creature. It can't be regenerated.
// End of the generated card header.
// Provisional (unread 396bde7cc86f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvatarOfWoe
    .keywords(Keywords::FEAR)
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(6),
        ))
        .on_the_stack()
        .only_if(&Condition::Compare(
            Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::EachPlayer,
                Filter::Types(Types::CREATURE),
            )),
            Comparison::AtLeast,
            Amount::Fixed(10),
        )),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::creature())
            .effect(&destroy_without_regeneration(target())),
    ])
    .card();
