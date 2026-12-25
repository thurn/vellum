// Generated from the card store by `just card header`: notes go below the end marker.
//! Karametra, God of Harvests {3}{G}{W}
//! Legendary Enchantment Creature — God, 6/7
//!
//! Indestructible
//! As long as your devotion to green and white is less than seven, Karametra isn't a creature.
//! Whenever you cast a creature spell, you may search your library for a Forest or Plains card, put
//! it onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (unread 8c7d6974170f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KarametraGodOfHarvests
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Devotion {
                    players: Players::You,
                    colors: Colors::GREEN.union(Colors::WHITE),
                },
                Comparison::LessThan,
                Amount::Fixed(7),
            )),
            modifications: &[Modification::RemoveTypes(Types::CREATURE)],
        }),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&may(
            you(),
            &search(
                you(),
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Forest),
                    Filter::Subtype(Subtype::Plains),
                ]),
                Found::OntoBattlefieldTapped,
            ),
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();
