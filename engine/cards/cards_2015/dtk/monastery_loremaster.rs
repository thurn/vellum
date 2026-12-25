// Generated from the card store by `just card header`: notes go below the end marker.
//! Monastery Loremaster {3}{U}
//! Creature — Djinn Wizard, 3/2
//!
//! Megamorph {5}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up
//! any time for its megamorph cost and put a +1/+1 counter on it.)
//! When this creature is turned face up, return target noncreature, nonland card from your
//! graveyard to your hand.
// End of the generated card header.
// Provisional (unread 9a2bbe0422db, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MonasteryLoremaster
    .abilities(&[Ability::triggered(&Trigger::TURNED_FACE_UP)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Not(&Filter::Types(Types::CREATURE)),
                Filter::Not(&Filter::Types(Types::LAND)),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&return_to_hand(target()))])
    .casting(&[CastingOption::Megamorph(Cost::mana(mana("{5}{U}")))])
    .card();
