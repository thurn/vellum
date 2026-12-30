// Generated from the card store by `just card header`: notes go below the end marker.
//! Abandon Hope {X}{1}{B}
//! Sorcery
//!
//! As an additional cost to cast this spell, discard X cards.
//! Look at target opponent's hand and choose X cards from it. That player discards those cards.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbandonHope
    .additional_cost(&[CostPart::discard_x()])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            look_at(you(), hand_of(&target_player())),
            Effect::ChooseCards {
                player: you(),
                among: cards_in(Zone::Hand, &target_player(), Filter::Any),
                count: Amount::X,
                limit: PickLimit::Exactly,
                prompt: Prompt::new(Purpose::Choose),
            },
            discard_cards(those()),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And]).refers(&[
        (0, Reference::It),
        (1, Reference::That(ReferenceNoun::Card)),
    ])])
    .card();
