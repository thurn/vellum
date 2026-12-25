// Generated from the card store by `just card header`: notes go below the end marker.
//! Tiger Shark, Abyssal Hunter {2}{U/B}{U/B}
//! Legendary Creature — Shark Human Villain, 2/3
//!
//! Whenever Tiger Shark enters or attacks, he connives. (Draw a card, then discard a card. If you
//! discarded a nonland card, put a +1/+1 counter on this creature.)
//! {4}{U/B}: Tiger Shark can't be blocked this turn.
// End of the generated card header.
// Provisional (unread 78a067cb17e2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = connives(this());

pub static CARD: CardDef = Printed::TigerSharkAbyssalHunter
    .abilities(&[
        when_enters(&PAIRED_EFFECT_0),
        whenever_attacks(&PAIRED_EFFECT_0).in_paragraph_before(),
        Ability::activated(Cost::mana(mana("{U/B}{4}"))).effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(this()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
