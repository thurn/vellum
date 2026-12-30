// Generated from the card store by `just card header`: notes go below the end marker.
//! Unmask {3}{B}
//! Sorcery
//!
//! You may exile a black card from your hand rather than pay this spell's mana cost.
//! Target player reveals their hand. You choose a nonland card from it. That player discards that
//! card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Unmask
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            reveal(hand_of(&target_player())),
            choose(
                you(),
                cards_in(Zone::Hand, &target_player(), nonland()),
                Prompt::new(Purpose::Choose).most(1),
            ),
            discard_cards(those()),
        ]))])
    .casting(&[CastingOption::Alternative {
        condition: None,
        cost: ManaCost::NONE,
        parts: &[CostPart::exile(
            1,
            Zone::Hand,
            Filter::Colors(Colors::BLACK),
        )],
    }])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::It),
        (1, Reference::That(ReferenceNoun::Card)),
    ])])
    .card();
