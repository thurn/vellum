// Generated from the card store by `just card header`: notes go below the end marker.
//! Song of Stupefaction {1}{U}
//! Enchantment — Aura
//!
//! Enchant creature or Vehicle
//! When this Aura enters, you may mill two cards. (You may put the top two cards of your library
//! into your graveyard.)
//! Fathomless descent — Enchanted permanent gets -X/-0, where X is the number of permanent cards in
//! your graveyard.
// End of the generated card header.
// Provisional (unread 9066bd0e2ee6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SongOfStupefaction
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::AnyOf(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Vehicle),
        ]))),
        when_enters(&may(you(), &mill(you(), 2))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::PERMANENT),
                )),
                &Amount::Fixed(0),
                PtSigns::Minus,
            )],
        })
        .where_x(),
    ])
    .flavor_words(&[FlavorWord::new(2, "Fathomless descent")])
    .card();
