// Generated from the card store by `just card header`: notes go below the end marker.
//! Induce Paranoia {2}{U}{U}
//! Instant
//!
//! Counter target spell. If {B} was spent to cast this spell, that spell's controller mills X
//! cards, where X is the spell's mana value.
// End of the generated card header.
// Provisional (unread ccd311039afb, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InduceParanoia
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            counter(target()),
            if_then(
                Condition::SpentMana(mana("{B}")),
                &Effect::Mill {
                    player: controller_of(target()),
                    count: Amount::ManaValue(target()),
                },
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::That(ReferenceNoun::Spell)),
        (2, Reference::The(ReferenceNoun::Spell)),
    ])])
    .card();
