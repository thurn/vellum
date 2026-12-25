// Generated from the card store by `just card header`: notes go below the end marker.
//! Bedlam Reveler {6}{R}{R}
//! Creature — Devil Horror, 3/4
//!
//! This spell costs {1} less to cast for each instant and sorcery card in your graveyard.
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! When this creature enters, discard your hand, then draw three cards.
// End of the generated card header.
// Provisional (unread 0e08bec7331f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BedlamReveler
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::INSTANT.union(Types::SORCERY)),
            ))),
        ))
        .on_the_stack(),
        Ability::prowess(),
        when_enters(&sequence(&[
            Effect::Discard {
                player: you(),
                count: Amount::Count(&hand_of(&Players::You)),
            },
            draw(you(), 3),
        ])),
    ])
    .wordings(&[Wording::of(2).joined(&[Join::Then])])
    .card();
