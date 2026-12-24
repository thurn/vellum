// Generated from the card store by `just card header`: notes go below the end marker.
//! Outlaw Stitcher {3}{U}
//! Creature — Human Warlock, 1/4
//!
//! When this creature enters, create a 2/2 blue and black Zombie Rogue creature token, then put two
//! +1/+1 counters on that token for each spell you've cast this turn other than the first.
//! Plot {4}{U} (You may pay {4}{U} and exile this card from your hand. Cast it as a sorcery on a
//! later turn without paying its mana cost. Plot only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ZOMBIE_ROGUE: CardDef = Token::ZombieRogueToken.card();

/// "Each spell you've cast this turn other than the first."
const SPELLS_BEYOND_THE_FIRST: Amount =
    Amount::Difference(&Amount::SpellsCast(Players::You), &Amount::Fixed(1));

pub static CARD: CardDef = Printed::OutlawStitcher
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).effect(&sequence(&[
            create_tokens(you(), &ZOMBIE_ROGUE, 1),
            Effect::AddCounters {
                objects: those(),
                kind: CounterKind::PlusOne,
                count: Amount::Times(2, &SPELLS_BEYOND_THE_FIRST),
            },
        ])),
        Ability::plot(mana("{4}{U}")),
    ])
    .card()
    .creating(&[&ZOMBIE_ROGUE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
