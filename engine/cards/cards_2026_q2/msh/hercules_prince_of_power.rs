// Generated from the card store by `just card header`: notes go below the end marker.
//! Hercules, Prince of Power {2}{G}
//! Legendary Creature — Demigod Warrior Hero, 3/3
//!
//! Power-up — {4}{G}: Put a +1/+1 counter on Hercules. He gains vigilance, indestructible, and
//! haste until end of turn. (Activate each power-up ability only once. Reduce the cost by his mana
//! cost if he entered this turn.)
// End of the generated card header.
// Provisional (unread d0128e5bf791, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HerculesPrinceOfPower
    .abilities(&[Ability::activated(Cost::mana(mana("{4}{G}")))
        .power_up()
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            modify(
                this(),
                &[
                    Modification::AddKeywords(Keywords::VIGILANCE),
                    Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
                    Modification::AddKeywords(Keywords::HASTE),
                ],
                Duration::EndOfTurn,
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
