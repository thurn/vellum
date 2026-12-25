// Generated from the card store by `just card header`: notes go below the end marker.
//! Great Goblin, Foul-Hearted {3}{B}{R}
//! Legendary Creature — Goblin Noble, 3/3
//!
//! Whenever Great Goblin enters or attacks, amass Goblins 3. (Put three +1/+1 counters on an Army
//! you control. It's also a Goblin. If you don't control an Army, create a 0/0 black Goblin Army
//! creature token first.)
//! Armies you control have trample.
// End of the generated card header.
// Provisional (unread c78ebfc3f910, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = amass(crate::tokens::GOBLINS, 3);

pub static CARD: CardDef = Printed::GreatGoblinFoulHearted
    .abilities(&[
        when_enters(&PAIRED_EFFECT_0),
        whenever_attacks(&PAIRED_EFFECT_0).in_paragraph_before(),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Army),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
        }),
    ])
    .card()
    .creating(&[&crate::tokens::GOBLIN_ARMY]);
