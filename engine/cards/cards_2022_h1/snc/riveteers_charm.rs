// Generated from the card store by `just card header`: notes go below the end marker.
//! Riveteers Charm {B}{R}{G}
//! Instant
//!
//! Choose one —
//! • Target opponent sacrifices a creature or planeswalker they control with the greatest mana
//! value among creatures and planeswalkers they control.
//! • Exile the top three cards of your library. Until your next end step, you may play those cards.
//! • Exile target player's graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURE_OR_PLANESWALKER: Types = Types::CREATURE.union(Types::PLANESWALKER);

/// "A creature or planeswalker they control with the greatest mana value among creatures and
/// planeswalkers they control".
const GREATEST: Filter = Filter::All(&[
    Filter::Types(CREATURE_OR_PLANESWALKER),
    Filter::GreatestOfController(Stat::ManaValue, CREATURE_OR_PLANESWALKER),
]);

pub static CARD: CardDef = Printed::RiveteersCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &sacrifice_chosen(target_player(), GREATEST, 1),
            &[TargetSpec::opponent()],
        ),
        Mode::new(
            &sequence(&[
                exile(top_of_library(&you(), 3)),
                permit_cast(
                    you(),
                    those(),
                    Duration::UntilYourNextEndStep,
                    CastTerms::PLAIN.played(),
                ),
            ]),
            &[],
        ),
        Mode::new(
            &exile(graveyard_of(&target_player())),
            &[TargetSpec::player()],
        ),
    ]))])
    .card();
