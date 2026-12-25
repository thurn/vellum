// Generated from the card store by `just card header`: notes go below the end marker.
//! Cease {1}{B/G}
//! Instant
//!
//! Exile up to two target cards from a single graveyard. Target player gains 2 life and draws a
//! card.
//!
//! Desist {4}{G/W}{G/W}
//! Sorcery
//!
//! Destroy all artifacts and enchantments.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::CeaseDesist,
    PrintedShape::Cease,
    &[
        Printed::Cease
            .abilities(&[Ability::spell()
                .targeting(&[
                    TargetSpec::up_to(2, TargetKind::GraveyardCard, Filter::Any).same_owner(),
                    TargetSpec::player(),
                ])
                .effect(&sequence(&[
                    exile(target()),
                    gain_life(nth_target_player(1), 2),
                    draw(nth_target_player(1), 1),
                ]))])
            .wordings(&[Wording::of(0).joined(&[Join::Stop, Join::And])]),
        Printed::Desist.abilities(&[Ability::spell().effect(&destroy(permanents(Filter::AnyOf(
            &[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ],
        ))))]),
    ],
);
