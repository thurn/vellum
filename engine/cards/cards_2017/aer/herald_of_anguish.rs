// Generated from the card store by `just card header`: notes go below the end marker.
//! Herald of Anguish {5}{B}{B}
//! Creature — Demon, 5/5
//!
//! Improvise (Your artifacts can help cast this spell. Each artifact you tap after you're done
//! activating mana abilities pays for {1}.)
//! Flying
//! At the beginning of your end step, each opponent discards a card.
//! {1}{B}, Sacrifice an artifact: Target creature gets -2/-2 until end of turn.
// End of the generated card header.
// Phase draft 71b46dc3cd01: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeraldOfAnguish
    .keywords(Keywords::FLYING.union(Keywords::IMPROVISE))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .effect(&discard(each_opponent(), 1)),
        Ability::activated(Cost::of(
            mana("{1}{B}"),
            &[CostPart::sacrifice(Filter::Types(Types::ARTIFACT))],
        ))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-2, -2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
