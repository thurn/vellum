// Generated from the card store by `just card header`: notes go below the end marker.
//! Phthisis {3}{B}{B}{B}{B}
//! Sorcery
//!
//! Destroy target creature. Its controller loses life equal to its power plus its toughness.
//! Suspend 5—{1}{B} (Rather than cast this card from your hand, you may pay {1}{B} and exile it
//! with five time counters on it. At the beginning of your upkeep, remove a time counter. When the
//! last is removed, you may cast it without paying its mana cost.)
// End of the generated card header.
// Provisional (unread d52139d9136e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::Phthisis
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                destroy(target()),
                Effect::LoseLife {
                    player: controller_of(target()),
                    amount: Amount::Sum(
                        &Amount::Power(Objects::Target(SpecIx::new(0))),
                        &Amount::Toughness(Objects::Target(SpecIx::new(0))),
                    ),
                },
            ])),
        Ability::suspend(5, mana("{1}{B}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
    ])
    .card();
