// Generated from the card store by `just card header`: notes go below the end marker.
//! Command the Dreadhorde {4}{B}{B}
//! Sorcery
//!
//! Choose any number of target creature and/or planeswalker cards in graveyards. Command the
//! Dreadhorde deals damage to you equal to the total mana value of those cards. Put them onto the
//! battlefield under your control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CommandTheDreadhorde
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            u8::MAX,
            TargetKind::GraveyardCard,
            Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
        ))
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Players(you()),
                amount: Amount::ManaValue(target()),
            },
            put_onto_battlefield(&onto_battlefield_under(target(), you())),
        ]))])
    .card();
