// Generated from the card store by `just card header`: notes go below the end marker.
//! Gadwick's First Duel {1}{U}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Create a Cursed Role token attached to up to one target creature. (If you control another
//! Role on it, put that one into the graveyard. Enchanted creature is 1/1.)
//! II — Scry 2.
//! III — When you next cast an instant or sorcery spell with mana value 3 or less this turn, copy
//! that spell. You may choose new targets for the copy.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{CURSED_ROLE, create_role};

/// "An instant or sorcery spell with mana value 3 or less."
const SMALL_INSTANT_OR_SORCERY: Filter =
    Filter::All(&[instant_or_sorcery(), mana_value_at_most(3)]);

pub static CARD: CardDef = Printed::GadwicksFirstDuel
    .abilities(&[
        Ability::chapter(1)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&Effect::Keyword(&create_role(&CURSED_ROLE, target()))),
        Ability::chapter(2).effect(&scry(you(), 2)),
        Ability::chapter(3).effect(&delay(3)),
        Ability::triggered(
            &Trigger::casts(Players::You, SMALL_INSTANT_OR_SORCERY).next_this_turn(),
        )
        .effect(&copy_spell(Objects::TriggeredOn)),
    ])
    .card()
    .creating(&[&CURSED_ROLE]);
