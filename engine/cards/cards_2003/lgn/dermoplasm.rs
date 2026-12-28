// Generated from the card store by `just card header`: notes go below the end marker.
//! Dermoplasm {2}{U}
//! Creature — Shapeshifter, 1/1
//!
//! Flying
//! Morph {2}{U}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
//! When this creature is turned face up, you may put a creature card with a morph ability from your
//! hand onto the battlefield face up. If you do, return this creature to its owner's hand.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Dermoplasm
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::TURNED_FACE_UP).effect(&sequence(&[
            sequence(&[
                may_choose_hidden(
                    you(),
                    cards_in(
                        Zone::Hand,
                        &you(),
                        Filter::All(&[Filter::Types(Types::CREATURE), Filter::HasMorph]),
                    ),
                    Prompt::new(Purpose::Look)
                        .most(1)
                        .places(Place::Battlefield, Place::None),
                ),
                put_onto_battlefield(&onto_battlefield(those())),
            ]),
            if_then(Condition::Did, &return_to_hand(this())),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name), (2, Reference::It)])])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{2}{U}{U}")))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
