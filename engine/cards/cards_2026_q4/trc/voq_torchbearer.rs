// Generated from the card store by `just card header`: notes go below the end marker.
//! Voq, Torchbearer {3}{B}
//! Legendary Creature — Klingon Spy, 4/3
//!
//! Menace
//! ChoH'a' — You may have Voq enter as a copy of a creature card in a graveyard, except he's a
//! Klingon Spy in addition to his other types and has menace.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoqTorchbearer
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::replacing(&Replacement::enter_as_copy_of_card(
        &Filter::Types(Types::CREATURE),
        Some(ExceptIx::new(0)),
        None,
    ))])
    .excepts(&[CopyException(&[
        CopyChange::AddSubtype(Subtype::Klingon),
        CopyChange::AddSubtype(Subtype::Spy),
        CopyChange::AddKeywords(Keywords::MENACE),
    ])])
    .flavor_words(&[FlavorWord::new(0, "ChoH'a'")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("Voq enters as a copy of a creature card in an opponent's graveyard, with menace")
        .hand(P0, &[Card::VoqTorchbearer])
        .battlefield(P0, &[Card::Swamp; 4])
        .graveyard(P1, &[Prop::GreenWhiteCreature])
        .actions(&[
            ME.casts(Card::VoqTorchbearer),
            Resolve,
            ME.chooses(DecisionKind::ChooseUpTo, Prop::GreenWhiteCreature),
            ME.controls(Prop::GreenWhiteCreature, 1),
            ME.pt(Prop::GreenWhiteCreature, 3, 3),
            THEM.has(Zone::Graveyard, Prop::GreenWhiteCreature, 1),
        ])];
}
