// Generated from the card store by `just card header`: notes go below the end marker.
//! Overlord of the Floodpits {3}{U}{U}
//! Enchantment Creature — Avatar Horror, 5/3
//!
//! Impending 4—{1}{U}{U} (If you cast this spell for its impending cost, it enters with four time
//! counters and isn't a creature until the last is removed. At the beginning of your end step,
//! remove a time counter from it.)
//! Flying
//! Whenever this permanent enters or attacks, draw two cards, then discard a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static EFFECT: Effect = sequence(&[draw(you(), 2), discard(you(), 1)]);

pub static CARD: CardDef = Printed::OverlordOfTheFloodpits
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::impending(),
        Ability::impending_countdown(),
        when_enters(&EFFECT),
        whenever_attacks(&EFFECT).in_paragraph_before(),
    ])
    .wordings(&[
        Wording::of(2).joined(&[Join::Then]),
        Wording::of(3).joined(&[Join::Then]),
    ])
    .casting(&[CastingOption::Impending {
        cost: mana("{1}{U}{U}"),
        counters: 4,
    }])
    .card();
