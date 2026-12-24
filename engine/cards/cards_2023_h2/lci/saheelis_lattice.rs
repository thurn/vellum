// Generated from the card store by `just card header`: notes go below the end marker.
//! Saheeli's Lattice {1}{R}
//! Artifact
//!
//! When this artifact enters, you may discard a card. If you do, draw two cards.
//! Craft with one or more Dinosaurs {4}{R} ({4}{R}, Exile this artifact, Exile one or more
//! Dinosaurs you control and/or Dinosaur cards from your graveyard: Return this card transformed
//! under its owner's control. Craft only as a sorcery.)
//!
//! Mastercraft Raptor
//! Artifact Creature — Dinosaur, */4
//!
//! Mastercraft Raptor's power is equal to the total power of the exiled cards used to craft it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::SaheelisLattice,
    PrintedShape::SaheelisLattice,
    &[
        Printed::SaheelisLattice.abilities(&[
            when_enters(&sequence(&[
                may(you(), &discard(you(), 1)),
                if_then(Condition::Did, &draw(you(), 2)),
            ])),
            Ability::craft(Cost::of(
                mana("{4}{R}"),
                &CostPart::craft(Chosen::materials(
                    Filter::Subtype(Subtype::Dinosaur),
                    Measure::AtLeast(1),
                )),
            )),
        ]),
        Printed::MastercraftRaptor.abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[power_is(&Amount::Power(Objects::ExiledWithThis))],
        })]),
    ],
);
