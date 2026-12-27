// Generated from the card store by `just card header`: notes go below the end marker.
//! Aetherwind Basker {4}{G}{G}{G}
//! Creature — Lizard, 7/7
//!
//! Trample
//! Whenever this creature enters or attacks, you get {E} (an energy counter) for each creature you
//! control.
//! Pay {E}: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = Effect::AddPlayerCounters {
    player: you(),
    kind: CounterKind::Energy,
    count: Amount::Count(&permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ]))),
};

pub static CARD: CardDef = Printed::AetherwindBasker
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        when_enters(&PAIRED_EFFECT_0),
        whenever_attacks(&PAIRED_EFFECT_0).in_paragraph_before(),
        Ability::activated(Cost::of_parts(&[CostPart::PayCounters(
            CounterKind::Energy,
            1,
        )]))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
