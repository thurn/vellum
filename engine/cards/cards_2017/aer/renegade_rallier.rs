// Generated from the card store by `just card header`: notes go below the end marker.
//! Renegade Rallier {1}{G}{W}
//! Creature — Human Warrior, 3/2
//!
//! Revolt — When this creature enters, if a permanent left the battlefield under your control this
//! turn, return target permanent card with mana value 2 or less from your graveyard to the
//! battlefield.
// End of the generated card header.
// Provisional (unread d11eb50d6703, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RenegadeRallier
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Tally(Players::You, Tally::PermanentsLeft, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .revolt()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::Whose(&Players::You),
                mana_value_at_most(2),
            ]),
        ))
        .effect(&return_to_battlefield(target()))])
    .card();
