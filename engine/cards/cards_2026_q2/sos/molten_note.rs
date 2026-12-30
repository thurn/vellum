// Generated from the card store by `just card header`: notes go below the end marker.
//! Molten Note {X}{R}{W}
//! Sorcery
//!
//! Molten Note deals damage to target creature equal to the amount of mana spent to cast this
//! spell. Untap all creatures you control.
//! Flashback {6}{R}{W} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (unread 32b23406cf09, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoltenNote
    .abilities(&[Ability::spell()
        .recipient_first()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Paid(PaidAmount::ManaSpent(Objects::This)),
            },
            Effect::Untap(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .casting(&[CastingOption::Flashback {
        cost: mana("{6}{R}{W}"),
        parts: &[],
    }])
    .card();
