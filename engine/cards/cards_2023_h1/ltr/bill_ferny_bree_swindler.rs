// Generated from the card store by `just card header`: notes go below the end marker.
//! Bill Ferny, Bree Swindler {1}{U}
//! Legendary Creature — Human Rogue, 2/1
//!
//! Whenever Bill Ferny becomes blocked, choose one —
//! • Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of
//! any color.")
//! • Target opponent gains control of target Horse you control. If they do, remove Bill Ferny from
//! combat and create three Treasure tokens.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

static MODES: Modal = Modal::choose_one(&[
    Mode::new(&create_tokens(you(), &TREASURE, 1), &[]),
    Mode::new(
        &sequence(&[
            modify(
                nth_target(1),
                &[Modification::ControlBy(&target_player())],
                Duration::Indefinite,
            ),
            if_then(
                Condition::Did,
                &sequence(&[
                    Effect::Keyword(&KeywordEffect::Combat(CombatEffect::RemoveFromCombat(
                        this(),
                    ))),
                    create_tokens(you(), &TREASURE, 3),
                ]),
            ),
        ]),
        &[
            TargetSpec::opponent(),
            TargetSpec::permanent(Filter::All(&[Filter::Subtype(Subtype::Horse), yours()])),
        ],
    ),
]);

pub static CARD: CardDef = Printed::BillFernyBreeSwindler
    .abilities(&[Ability::triggered(&Trigger::BECOMES_BLOCKED).choosing(&MODES)])
    .card()
    .creating(&[&TREASURE]);
