// Generated from the card store by `just card header`: notes go below the end marker.
//! Root Elemental {4}{G}{G}
//! Creature — Elemental, 6/5
//!
//! Morph {5}{G}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
//! When this creature is turned face up, you may put a creature card from your hand onto the
//! battlefield.
// End of the generated card header.
// Provisional (unread 2e37eaec3c92, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RootElemental
    .abilities(&[
        Ability::triggered(&Trigger::TURNED_FACE_UP).effect(&sequence(&[
            may_choose_hidden(
                you(),
                cards_in(Zone::Hand, &you(), Filter::Types(Types::CREATURE)),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&onto_battlefield(those())),
        ])),
    ])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{5}{G}{G}")))])
    .card();
