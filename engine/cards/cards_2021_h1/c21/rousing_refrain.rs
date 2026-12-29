// Generated from the card store by `just card header`: notes go below the end marker.
//! Rousing Refrain {3}{R}{R}
//! Sorcery
//!
//! Add {R} for each card in target opponent's hand. Until end of turn, you don't lose this mana as
//! steps and phases end. Exile Rousing Refrain with three time counters on it.
//! Suspend 3—{1}{R} (Rather than cast this card from your hand, you may pay {1}{R} and exile it
//! with three time counters on it. At the beginning of your upkeep, remove a time counter. When the
//! last is removed, you may cast it without paying its mana cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RousingRefrain
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                Effect::Mana(ManaGain::Kept {
                    player: Players::You,
                    color: ManaColor::Red,
                    amount: Amount::Count(&hand_of(&target_player())),
                    until: Duration::EndOfTurn,
                }),
                exile(this()),
                add_counters(those(), CounterKind::Time, 3),
            ])),
        Ability::suspend(3, mana("{1}{R}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
    ])
    .card();
