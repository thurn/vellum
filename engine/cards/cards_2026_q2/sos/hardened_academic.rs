// Generated from the card store by `just card header`: notes go below the end marker.
//! Hardened Academic {R}{W}
//! Creature — Bird Cleric, 2/1
//!
//! Flying, haste
//! Discard a card: This creature gains lifelink until end of turn.
//! Whenever one or more cards leave your graveyard, put a +1/+1 counter on target creature you
//! control.
// End of the generated card header.
// Provisional (unread 6999893b1bde, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HardenedAcademic
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)])).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::LIFELINK)],
            Duration::EndOfTurn,
        )),
        Ability::triggered(
            &const { Trigger::leaves_graveyard(Players::You, Filter::Any).batched() },
        )
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();
