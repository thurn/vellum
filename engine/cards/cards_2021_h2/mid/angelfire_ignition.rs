// Generated from the card store by `just card header`: notes go below the end marker.
//! Angelfire Ignition {1}{R}{W}
//! Sorcery
//!
//! Put two +1/+1 counters on target creature. It gains vigilance, trample, lifelink,
//! indestructible, and haste until end of turn.
//! Flashback {2}{R}{W} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (unread 5ac2e12f7eaa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngelfireIgnition
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 2),
            modify(
                target(),
                &[
                    Modification::AddKeywords(Keywords::VIGILANCE),
                    Modification::AddKeywords(Keywords::TRAMPLE),
                    Modification::AddKeywords(Keywords::LIFELINK),
                    Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
                    Modification::AddKeywords(Keywords::HASTE),
                ],
                Duration::EndOfTurn,
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .casting(&[CastingOption::Flashback {
        cost: mana("{2}{R}{W}"),
        parts: &[],
    }])
    .card();
