// Generated from the card store by `just card header`: notes go below the end marker.
//! Evolution Vat {3}
//! Artifact
//!
//! {3}, {T}: Tap target creature and put a +1/+1 counter on it. Until end of turn, that creature
//! gains "{2}{G}{U}: Double the number of +1/+1 counters on this creature."
// End of the generated card header.
// Provisional (unread beffc0daeda1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EvolutionVat
    .abilities(
        &[Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                Effect::Tap(target()),
                add_counters(target(), CounterKind::PlusOne, 1),
                modify(target(), &[Modification::grant(0)], Duration::EndOfTurn),
            ]))],
    )
    .wordings(&[Wording::of(0).joined(&[Join::And]).refers(&[
        (0, Reference::It),
        (1, Reference::That(ReferenceNoun::Creature)),
    ])])
    .grants(&[Ability::activated(Cost::mana(mana("{2}{G}{U}")))
        .effect(&double_counters(this(), CounterKind::PlusOne))])
    .card();
