// Generated from the card store by `just card header`: notes go below the end marker.
//! Essence Infusion {1}{B}
//! Sorcery
//!
//! Put two +1/+1 counters on target creature. It gains lifelink until end of turn.
// End of the generated card header.
// Provisional (unread f637b5b59230, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EssenceInfusion
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 2),
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::LIFELINK)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
