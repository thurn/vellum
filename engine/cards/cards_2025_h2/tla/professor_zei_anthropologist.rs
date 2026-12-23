// Generated from the card store by `just card header`: notes go below the end marker.
//! Professor Zei, Anthropologist {U/R}{U/R}
//! Legendary Creature — Human Advisor Ally, 0/3
//!
//! {T}, Discard a card: Draw a card.
//! {1}, {T}, Sacrifice Professor Zei: Return target instant or sorcery card from your graveyard to
//! your hand. Activate only during your turn.
// End of the generated card header.
// Provisional (oracle-gap, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ProfessorZeiAnthropologist
    .abilities(&[
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::discard(Filter::Any),
        ]))
        .effect(&draw(you(), 1)),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .during_your_turn()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::INSTANT.union(Types::SORCERY)),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();
