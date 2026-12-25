// Generated from the card store by `just card header`: notes go below the end marker.
//! Chandra, Hope's Beacon {4}{R}{R}
//! Legendary Planeswalker — Chandra, loyalty 5
//!
//! Whenever you cast an instant or sorcery spell, copy it. You may choose new targets for the copy.
//! This ability triggers only once each turn.
//! +2: Add two mana in any combination of colors.
//! +1: Exile the top five cards of your library. Until the end of your next turn, you may cast an
//! instant or sorcery spell from among those exiled cards.
//! −X: Chandra deals X damage to each of up to two targets.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::ChandraHopesBeacon
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()))
            .triggers_once_each_turn()
            .effect(&copy_spell(Objects::TriggeredOn)),
        Ability::activated(Cost::loyalty(2))
            .effect(&add_mana_in_any_combination(you(), Amount::Fixed(2))),
        Ability::activated(Cost::loyalty(1)).effect(&sequence(&[
            exile(top_of_library(&Players::You, 5)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfYourNextTurn,
                CastTerms::PLAIN.spells(&instant_or_sorcery()).once(),
            ),
        ])),
        Ability::activated(Cost::loyalty_x())
            .target(&TargetSpec::any_target().range(0, 2))
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::X,
            }),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop])
        .refers(&[(0, Reference::It)])])
    .card();
