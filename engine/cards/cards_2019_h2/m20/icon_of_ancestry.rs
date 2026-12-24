// Generated from the card store by `just card header`: notes go below the end marker.
//! Icon of Ancestry {3}
//! Artifact
//!
//! As this artifact enters, choose a creature type.
//! Creatures you control of the chosen type get +1/+1.
//! {3}, {T}: Look at the top three cards of your library. You may reveal a creature card of the
//! chosen type from among them and put it into your hand. Put the rest on the bottom of your
//! library in a random order.
// End of the generated card header.
// Provisional (unread 3b68ef48a54b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IconOfAncestry
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Chosen(ChosenKind::CreatureType),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP])).effect(&dig(
            you(),
            3,
            Taken::Choose(&may_reveal_into_hand(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Chosen(ChosenKind::CreatureType),
            ]))),
            LibraryOrder::Random,
        )),
    ])
    .card();
