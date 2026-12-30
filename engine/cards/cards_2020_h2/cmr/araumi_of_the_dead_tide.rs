// Generated from the card store by `just card header`: notes go below the end marker.
//! Araumi of the Dead Tide {1}{U}{B}
//! Legendary Creature — Merfolk Wizard, 1/4
//!
//! {T}, Exile cards from your graveyard equal to the number of opponents you have: Target creature
//! card in your graveyard gains encore until end of turn. The encore cost is equal to its mana
//! cost. (Exile the creature card and pay its mana cost: For each opponent, create a token copy
//! that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning
//! of the next end step. Activate only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The number of opponents you have".
static OPPONENTS: Amount = Amount::PlayersWho(Players::EachOpponent, &Condition::All(&[]));

/// What encore does, whose delayed sacrifice is this card's ability at index 1.
static ENCORE: Effect = for_each_player(each_opponent(), &sequence(&Ability::encore_steps(1)));

pub static CARD: CardDef = Printed::AraumiOfTheDeadTide
    .abilities(&[
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::exile_counted_from_graveyard(Filter::Any, &OPPONENTS),
        ]))
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            creature(),
            yours(),
        ])))
        .effect(&grant_card_ability(target(), 0)),
        Ability::encore_sacrifice(),
    ])
    .grants(&[Ability::encore_for_its_mana_cost(&ENCORE)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
