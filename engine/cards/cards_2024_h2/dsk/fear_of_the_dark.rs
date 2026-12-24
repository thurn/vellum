// Generated from the card store by `just card header`: notes go below the end marker.
//! Fear of the Dark {4}{B}
//! Enchantment Creature — Nightmare, 5/5
//!
//! Whenever this creature attacks, if defending player controls no Glimmer creatures, it gains
//! menace and deathtouch until end of turn. (A creature with menace can't be blocked except by two
//! or more creatures.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const GLIMMERS: Objects = permanents_controlled_by(
    &Players::DefendingPlayer,
    Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Subtype(Subtype::Glimmer),
    ]),
);

pub static CARD: CardDef = Printed::FearOfTheDark
    .abilities(&[whenever_attacks(&modify(
        this(),
        &[Modification::AddKeywords(
            Keywords::MENACE.union(Keywords::DEATHTOUCH),
        )],
        Duration::EndOfTurn,
    ))
    .only_if(&Condition::Compare(
        Amount::Count(&GLIMMERS),
        Comparison::AtMost,
        Amount::Fixed(0),
    ))])
    .card();
