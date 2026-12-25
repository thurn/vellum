// Generated from the card store by `just card header`: notes go below the end marker.
//! Cryptex {2}
//! Artifact
//!
//! {T}, Collect evidence 3: Add one mana of any color. Put an unlock counter on this artifact. (To
//! collect evidence 3, exile cards with total mana value 3 or greater from your graveyard.)
//! Sacrifice this artifact: Surveil 3, then draw three cards. Activate only if this artifact has
//! five or more unlock counters on it.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Cryptex
    .abilities(&[
        Ability::mana_then(
            Cost::of_parts(&[CostPart::TAP, CostPart::collect_evidence(3)]),
            &sequence(&[
                add_mana(you(), ManaSet::any_color(1)),
                add_counters(this(), CounterKind::Unlock, 1),
            ]),
        ),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
            .only_if(&Condition::Compare(
                Amount::Counters(Objects::This, CounterKind::Unlock),
                Comparison::AtLeast,
                Amount::Fixed(5),
            ))
            .effect(&sequence(&[surveil(you(), 3), draw(you(), 3)])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Then])])
    .card();
