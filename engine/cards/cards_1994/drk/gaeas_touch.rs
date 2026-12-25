// Generated from the card store by `just card header`: notes go below the end marker.
//! Gaea's Touch {G}{G}
//! Enchantment
//!
//! {0}: You may put a basic Forest card from your hand onto the battlefield. Activate only as a
//! sorcery and only once each turn.
//! Sacrifice this enchantment: Add {G}{G}.
// End of the generated card header.
// Provisional (unread cd8df8efb37d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GaeasTouch
    .abilities(&[
        Ability::activated(Cost::mana(ManaCost::NONE))
            .once_each_turn()
            .as_a_sorcery()
            .effect(&sequence(&[
                may_choose_hidden(
                    you(),
                    cards_in(
                        Zone::Hand,
                        &you(),
                        Filter::All(&[
                            Filter::Subtype(Subtype::Forest),
                            Filter::Supertypes(Supertypes::BASIC),
                        ]),
                    ),
                    Prompt::new(Purpose::Look)
                        .most(1)
                        .places(Place::Battlefield, Place::None),
                ),
                put_onto_battlefield(&onto_battlefield(those())),
            ])),
        Ability::mana(
            Cost::of_parts(&[CostPart::SACRIFICE]),
            ManaSet::of(ManaColor::Green, 2),
        ),
    ])
    .card();
