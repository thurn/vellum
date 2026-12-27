// Generated from the card store by `just card header`: notes go below the end marker.
//! Divine Congregation {3}{W}
//! Sorcery
//!
//! You gain 2 life for each creature target player controls.
//! Suspend 5—{1}{W} (Rather than cast this card from your hand, you may pay {1}{W} and exile it
//! with five time counters on it. At the beginning of your upkeep, remove a time counter. When the
//! last is removed, you may cast it without paying its mana cost.)
// End of the generated card header.
// Provisional (unread 3cdeaf29fcd6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DivineCongregation
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::player())
            .effect(&Effect::GainLife {
                player: you(),
                amount: Amount::Times(
                    2,
                    &Amount::Count(&permanents_controlled_by(
                        &target_player(),
                        Filter::Types(Types::CREATURE),
                    )),
                ),
            }),
        Ability::suspend(5, mana("{1}{W}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
    ])
    .card();
