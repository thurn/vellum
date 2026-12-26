// Generated from the card store by `just card header`: notes go below the end marker.
//! Wicked Guardian {3}{B}
//! Creature — Human Noble, 4/2
//!
//! When this creature enters, you may have it deal 2 damage to another creature you control. If you
//! do, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static OTHER_CREATURE: Objects = Objects::Other(&Objects::All {
    zone: Zone::Battlefield,
    filter: Filter::All(&[creature(), yours()]),
});

pub static CARD: CardDef = Printed::WickedGuardian
    .abilities(&[when_enters(&sequence(&[
        may_choose(you(), OTHER_CREATURE, Prompt::new(Purpose::Choose).most(1)),
        if_then(
            if_you_do(),
            &sequence(&[
                damage_from(this(), &Recipients::Permanents(those()), Amount::Fixed(2)),
                draw(you(), 1),
            ]),
        ),
    ]))])
    .card();
