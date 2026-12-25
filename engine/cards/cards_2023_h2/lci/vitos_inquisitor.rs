// Generated from the card store by `just card header`: notes go below the end marker.
//! Vito's Inquisitor {3}{B}
//! Creature — Vampire Knight, 3/3
//!
//! {B}, Sacrifice another creature or artifact: Put a +1/+1 counter on this creature. It gains
//! menace until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VitosInquisitor
    .abilities(&[Ability::activated(Cost::of(
        mana("{B}"),
        &[CostPart::sacrifice_another(Filter::AnyOf(&[
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::ARTIFACT),
        ]))],
    ))
    .effect(&sequence(&[
        add_counters(this(), CounterKind::PlusOne, 1),
        modify(
            this(),
            &[Modification::AddKeywords(Keywords::MENACE)],
            Duration::EndOfTurn,
        ),
    ]))])
    .card();
