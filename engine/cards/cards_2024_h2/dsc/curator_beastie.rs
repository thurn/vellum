// Generated from the card store by `just card header`: notes go below the end marker.
//! Curator Beastie {4}{G}{G}
//! Creature — Beast, 6/6
//!
//! Reach
//! Colorless creatures you control enter with two additional +1/+1 counters on them.
//! Whenever this creature enters or attacks, manifest dread. (Look at the top two cards of your
//! library. Put one onto the battlefield face down as a 2/2 creature and the other into your
//! graveyard. Turn it face up any time for its mana cost if it's a creature card.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static DREAD: Effect = manifest_dread(you());

pub static CARD: CardDef = Printed::CuratorBeastie
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::replacing(&Replacement::others_enter_with_counters(
            &Filter::All(&[creature(), Filter::Colorless, yours()]),
            CounterKind::PlusOne,
            &Amount::Fixed(2),
        )),
        when_enters(&DREAD),
        whenever_attacks(&DREAD).in_paragraph_before(),
    ])
    .card();
