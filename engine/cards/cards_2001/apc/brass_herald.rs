// Generated from the card store by `just card header`: notes go below the end marker.
//! Brass Herald {6}
//! Artifact Creature — Golem, 2/2
//!
//! As this creature enters, choose a creature type.
//! When this creature enters, reveal the top four cards of your library. Put all creature cards of
//! the chosen type revealed this way into your hand and the rest on the bottom of your library in
//! any order.
//! Creatures of the chosen type get +1/+1.
// End of the generated card header.
// Provisional (unread e5ff6a2a29f1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrassHerald
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
        when_enters(&Effect::Dig {
            player: you(),
            library: None,
            look: Amount::Fixed(4),
            take: Taken::ChooseRevealed(&Choose {
                count: u8::MAX,
                up_to: false,
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Chosen(ChosenKind::CreatureType),
                ]),
                to: PutTo::Hand { reveal: false },
                different: None,
            }),
            top: 0,
            top_optional: false,
            rest: LibraryRest::Bottom(LibraryOrder::Any),
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Chosen(ChosenKind::CreatureType),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .card();
