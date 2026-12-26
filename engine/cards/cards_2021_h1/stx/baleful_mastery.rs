// Generated from the card store by `just card header`: notes go below the end marker.
//! Baleful Mastery {3}{B}
//! Instant
//!
//! You may pay {1}{B} rather than pay this spell's mana cost.
//! If the {1}{B} cost was paid, an opponent draws a card.
//! Exile target creature or planeswalker.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BalefulMastery
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Types(
            Types::CREATURE.union(Types::PLANESWALKER),
        )))
        .effect(&sequence(&[
            if_then(
                Condition::Paid(CastingKind::Alternative),
                &sequence(&[
                    choose_value(you(), ChosenKind::Opponent),
                    draw(Players::Chosen, 1),
                ]),
            ),
            exile(target()),
        ]))])
    .casting(&[CastingOption::alternative(mana("{1}{B}"), &[])])
    .card();
