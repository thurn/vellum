// Generated from the card store by `just card header`: notes go below the end marker.
//! Flight Spellbomb {1}
//! Artifact
//!
//! {T}, Sacrifice this artifact: Target creature gains flying until end of turn.
//! When this artifact is put into a graveyard from the battlefield, you may pay {U}. If you do,
//! draw a card.
// End of the generated card header.
// Provisional (unread 0757e14533e9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlightSpellbomb
    .abilities(&[
        Ability::activated(tap_and_sacrifice())
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            )),
        Ability::triggered(&Trigger::DIES).effect(&sequence(&[
            may_pay(you(), mana("{U}")),
            if_then(if_you_do(), &draw(you(), 1)),
        ])),
    ])
    .card();
