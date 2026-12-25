// Generated from the card store by `just card header`: notes go below the end marker.
//! Spinewoods Armadillo {4}{G}{G}
//! Creature — Armadillo, 7/7
//!
//! Reach
//! Ward {3} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {3}.)
//! {1}{G}, Discard this card: Search your library for a basic land card or a Desert card, reveal
//! it, put it into your hand, then shuffle. You gain 3 life.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpinewoodsArmadillo
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::ward(Cost::mana(mana("{3}"))),
        Ability::activated(Cost::of(mana("{1}{G}"), &[CostPart::DISCARD]))
            .in_hand()
            .effect(&sequence(&[
                search(
                    you(),
                    Filter::AnyOf(&[
                        Filter::All(&[
                            Filter::Types(Types::LAND),
                            Filter::Supertypes(Supertypes::BASIC),
                        ]),
                        Filter::Subtype(Subtype::Desert),
                    ]),
                    Found::RevealToHand,
                ),
                gain_life(you(), 3),
            ])),
    ])
    .card();
