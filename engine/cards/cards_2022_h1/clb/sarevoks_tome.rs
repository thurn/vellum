// Generated from the card store by `just card header`: notes go below the end marker.
//! Sarevok's Tome {4}
//! Artifact — Book
//!
//! When this artifact enters, you take the initiative.
//! {T}: Add {C}. If you have the initiative, add {C}{C} instead.
//! {3}, {T}: Exile cards from the top of your library until you exile a nonland card. You may cast
//! that card without paying its mana cost. Activate only if you've completed a dungeon.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const HAS_INITIATIVE: Condition = Condition::Holds(Players::You, PlayerDesignation::Initiative);

pub static CARD: CardDef = Printed::SarevoksTome
    .abilities(&[
        when_enters(&take_initiative(you())),
        Ability::mana_of(
            Cost::TAP,
            &[Term::counted(
                ManaColor::Colorless,
                Amount::If {
                    condition: &HAS_INITIATIVE,
                    then: &Amount::Fixed(2),
                    otherwise: &Amount::Fixed(1),
                },
            )],
        ),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .only_if(&Condition::CompletedDungeon(Players::You))
            .effect(&Effect::ExileUntil {
                player: you(),
                matching: ExileMatch::Card {
                    filter: nonland(),
                    below: None,
                },
                when_found: &may_cast_free(you(), those()),
            }),
    ])
    .card()
    .creating(&[
        &crate::designations::THE_INITIATIVE,
        &crate::tclb::undercity::CARD,
    ]);
