// Generated from the card store by `just card header`: notes go below the end marker.
//! Chandra, Heart of Fire {3}{R}{R}
//! Legendary Planeswalker — Chandra, loyalty 5
//!
//! +1: Discard your hand, then exile the top three cards of your library. Until end of turn, you
//! may play cards exiled this way.
//! +1: Chandra deals 2 damage to any target.
//! −9: Search your graveyard and library for any number of red instant and/or sorcery cards, exile
//! them, then shuffle. You may cast them this turn. Add six {R}.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::ChandraHeartOfFire
    .abilities(&[
        Ability::loyalty(1).effect(&sequence(&[
            Effect::Discard {
                player: you(),
                count: Amount::Count(&hand_of(&Players::You)),
            },
            exile(top_of_library(&you(), 3)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played(),
            ),
        ])),
        Ability::loyalty(1)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
        Ability::loyalty(-9).effect(&sequence(&[
            search_zones(
                you(),
                &you(),
                &[Zone::Graveyard, Zone::Library],
                Filter::All(&[Filter::Colors(Colors::RED), instant_or_sorcery()]),
                Found::Exile,
            ),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                const { CastTerms::PLAIN.worded_this_turn() },
            ),
            add_mana_of_kind(you(), ManaColor::Red, Amount::Fixed(6)),
        ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
