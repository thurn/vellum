// Generated from the card store by `just card header`: notes go below the end marker.
//! Coldsteel Heart {2}
//! Snow Artifact
//!
//! This artifact enters tapped.
//! As this artifact enters, choose a color.
//! {T}: Add one mana of the chosen color.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ColdsteelHeart
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
        Ability::mana_of(Cost::TAP, &[Term::chosen_color()]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Coldsteel Heart enters tapped and later makes one black mana for Dark Ritual",
    )
    .interaction(&[Card::DarkRitual])
    .battlefield(P0, &[Card::Plains; 2])
    .hand(P0, &[Card::ColdsteelHeart, Card::DarkRitual])
    .actions(&[
        ME.casts(Card::ColdsteelHeart),
        Resolve,
        ME.chooses_color(Colors::BLACK),
        ME.tapped(Card::ColdsteelHeart, 1),
        advance_to(3, TurnStep::PrecombatMain),
        ME.tapped(Card::ColdsteelHeart, 0),
        ME.casts(Card::DarkRitual),
        ME.tapped(Card::ColdsteelHeart, 1),
        ME.mana(ManaColor::Black, 0),
        Resolve,
        ME.mana(ManaColor::Black, 3),
    ])];
}
