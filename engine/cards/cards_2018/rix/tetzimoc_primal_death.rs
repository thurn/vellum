// Generated from the card store by `just card header`: notes go below the end marker.
//! Tetzimoc, Primal Death {4}{B}{B}
//! Legendary Creature — Elder Dinosaur, 6/6
//!
//! Deathtouch
//! {B}, Reveal this card from your hand: Put a prey counter on target creature. Activate only
//! during your turn.
//! When Tetzimoc enters, destroy each creature your opponents control with a prey counter on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TetzimocPrimalDeath
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::This(CostAction::Reveal)]))
            .in_hand()
            .during_your_turn()
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::Prey, 1)),
        when_enters(&destroy(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
            with_counter(CounterKind::Prey),
        ])))),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
