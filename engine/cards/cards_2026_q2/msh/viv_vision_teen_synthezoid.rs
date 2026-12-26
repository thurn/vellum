// Generated from the card store by `just card header`: notes go below the end marker.
//! Viv Vision, Teen Synthezoid {3}
//! Legendary Artifact Creature — Robot Hero, 2/2
//!
//! Flying
//! Cybernetic Senses — Whenever Viv Vision attacks, draw a card if her power is 4 or greater.
//! Power-up — {7}: Put two +1/+1 counters on Viv Vision. (Activate each power-up ability only once.
//! Reduce the cost by her mana cost if she entered this turn.)
// End of the generated card header.
// Provisional (unread d07dc12fa369, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VivVisionTeenSynthezoid
    .keywords(Keywords::FLYING)
    .abilities(&[
        whenever_attacks(&if_then(
            Condition::Compare(
                Amount::Power(Objects::This),
                Comparison::AtLeast,
                Amount::Fixed(4),
            ),
            &draw(you(), 1),
        )),
        Ability::activated(Cost::mana(mana("{7}")))
            .power_up()
            .effect(&add_counters(this(), CounterKind::PlusOne, 2)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .flavor_words(&[FlavorWord::new(0, "Cybernetic Senses")])
    .card();
