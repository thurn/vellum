// Generated from the card store by `just card header`: notes go below the end marker.
//! Uchbenbak, the Great Mistake {3}{U}{B}
//! Legendary Creature — Skeleton Horror, 6/4
//!
//! Vigilance, menace
//! Descend 8 — {4}{U}{B}: Return this card from your graveyard to the battlefield with a finality
//! counter on it. Activate only if there are eight or more permanent cards in your graveyard and
//! only as a sorcery. (If a creature with a finality counter on it would die, exile it instead.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::UchbenbakTheGreatMistake
    .keywords(Keywords::MENACE.union(Keywords::VIGILANCE))
    .abilities(&[Ability::activated(Cost::mana(mana("{4}{U}{B}")))
        .as_a_sorcery()
        .only_if(&Condition::Compare(
            Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::PERMANENT),
            )),
            Comparison::AtLeast,
            Amount::Fixed(8),
        ))
        .in_graveyard()
        .effect(&put_onto_battlefield(&PutOnto {
            objects: this(),
            under: None,
            tapped: false,
            linked: false,
            attacking: None,
            counters: &[(CounterKind::Finality, Amount::Fixed(1))],
            changed: &[],
            attacking_if: None,
            counters_if: None,
        }))])
    .flavor_words(&[FlavorWord::new(0, "Descend 8")])
    .card();
