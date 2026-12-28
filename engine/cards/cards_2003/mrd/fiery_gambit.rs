// Generated from the card store by `just card header`: notes go below the end marker.
//! Fiery Gambit {2}{R}
//! Sorcery
//!
//! Flip a coin until you lose a flip or choose to stop flipping. If you lose a flip, Fiery Gambit
//! has no effect. If you win one or more flips, Fiery Gambit deals 3 damage to target creature. If
//! you win two or more flips, Fiery Gambit deals 6 damage to each opponent. If you win three or
//! more flips, draw nine cards and untap all lands you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static DAMAGE_CREATURE: Effect = Effect::DealDamage {
    to: Recipients::Permanents(target()),
    amount: Amount::Fixed(3),
};

static DAMAGE_OPPONENTS: Effect = Effect::DealDamage {
    to: Recipients::Players(Players::EachOpponent),
    amount: Amount::Fixed(6),
};

static DRAW_AND_UNTAP: Effect = sequence(&[
    draw(you(), 9),
    Effect::Untap(permanents(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ]))),
]);

pub static CARD: CardDef = Printed::FieryGambit
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::Choice(ChoiceEffect::FlipUntilLossOrStop {
            rewards: [&DAMAGE_CREATURE, &DAMAGE_OPPONENTS, &DRAW_AND_UNTAP],
        }))])
    .card();
