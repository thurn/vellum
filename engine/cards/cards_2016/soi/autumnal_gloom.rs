// Generated from the card store by `just card header`: notes go below the end marker.
//! Autumnal Gloom {2}{G}
//! Enchantment
//!
//! {B}: Mill a card.
//! Delirium — At the beginning of your end step, if there are four or more card types among cards
//! in your graveyard, transform this enchantment.
//!
//! Ancient of the Equinox
//! Creature — Treefolk, 4/4
//!
//! Trample, hexproof
// End of the generated card header.
// Phase draft 9e7ebb16da84: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::AutumnalGloom,
    PrintedShape::AutumnalGloom,
    &[
        Printed::AutumnalGloom
            .abilities(&[
                Ability::activated(Cost::mana(mana("{B}"))).effect(&mill(you(), 1)),
                Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
                    .only_if(&Condition::Compare(
                        Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
                        Comparison::AtLeast,
                        Amount::Fixed(4),
                    ))
                    .effect(&transform(this())),
            ])
            .flavor_words(&[FlavorWord::new(1, "Delirium")]),
        Printed::AncientOfTheEquinox.keywords(Keywords::HEXPROOF.union(Keywords::TRAMPLE)),
    ],
);
