// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodsky Berserker {1}{B}
//! Creature — Human Berserker, 1/1
//!
//! Whenever you cast your second spell each turn, put two +1/+1 counters on this creature. It gains
//! menace until end of turn. (It can't be blocked except by two or more creatures.)
// End of the generated card header.
// Provisional (unread 5672cc77d6fc, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodskyBerserker
    .abilities(&[Ability::triggered(
        &Trigger::casts(Players::You, Filter::Any).numbered(CastNumber::ByCaster(2)),
    )
    .effect(&sequence(&[
        add_counters(this(), CounterKind::PlusOne, 2),
        modify(
            this(),
            &[Modification::AddKeywords(Keywords::MENACE)],
            Duration::EndOfTurn,
        ),
    ]))])
    .card();
