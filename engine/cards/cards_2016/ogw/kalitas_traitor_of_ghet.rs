// Generated from the card store by `just card header`: notes go below the end marker.
//! Kalitas, Traitor of Ghet {2}{B}{B}
//! Legendary Creature — Vampire Warrior, 3/4
//!
//! Lifelink
//! If a nontoken creature an opponent controls would die, instead exile that card and create a 2/2
//! black Zombie creature token.
//! {2}{B}, Sacrifice another Vampire or Zombie: Put two +1/+1 counters on Kalitas.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ZOMBIE: CardDef = Token::ZombieToken.card();

const DYING: Filter = Filter::All(&[
    creature(),
    nontoken(),
    Filter::Whose(&Players::EachOpponent),
]);

pub static CARD: CardDef = Printed::KalitasTraitorOfGhet
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::replacing(&Replacement::exiles_dying(&DYING)).effect(&create_tokens(
            you(),
            &ZOMBIE,
            1,
        )),
        Ability::activated(Cost::of(
            mana("{2}{B}"),
            &[CostPart::sacrifice_another(Filter::AnyOf(&[
                Filter::Subtype(Subtype::Vampire),
                Filter::Subtype(Subtype::Zombie),
            ]))],
        ))
        .effect(&add_counters(this(), CounterKind::PlusOne, 2)),
    ])
    .card()
    .creating(&[&ZOMBIE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
