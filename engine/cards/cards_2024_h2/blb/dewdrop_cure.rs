// Generated from the card store by `just card header`: notes go below the end marker.
//! Dewdrop Cure {2}{W}
//! Sorcery
//!
//! Gift a card (You may promise an opponent a gift as you cast this spell. If you do, they draw a
//! card before its other effects.)
//! Return up to two target creature cards each with mana value 2 or less from your graveyard to the
//! battlefield. If the gift was promised, instead return up to three target creature cards each
//! with mana value 2 or less from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::GIFT_A_CARD;

const SMALL_CREATURES: Filter = Filter::All(&[creature(), yours(), mana_value_at_most(2)]);

pub static CARD: CardDef = Printed::DewdropCure
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::up_to(2, TargetKind::GraveyardCard, SMALL_CREATURES)
                .unless_paid(CastingKind::Gift),
            TargetSpec::up_to(3, TargetKind::GraveyardCard, SMALL_CREATURES)
                .if_paid(CastingKind::Gift),
        ])
        .effect(&sequence(&[
            Effect::gift_promised(&GIFT_A_CARD),
            if_else(
                Condition::Paid(CastingKind::Gift),
                &return_to_battlefield(nth_target(1)),
                &return_to_battlefield(target()),
            ),
        ]))])
    .casting(&[CastingOption::Gift])
    .card();
