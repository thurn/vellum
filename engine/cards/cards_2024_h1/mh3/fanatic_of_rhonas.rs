// Generated from the card store by `just card header`: notes go below the end marker.
//! Fanatic of Rhonas {1}{G}
//! Creature — Snake Druid, 1/4
//!
//! {T}: Add {G}.
//! Ferocious — {T}: Add {G}{G}{G}{G}. Activate only if you control a creature with power 4 or
//! greater.
//! Eternalize {2}{G}{G} ({2}{G}{G}, Exile this card from your graveyard: Create a token that's a
//! copy of it, except it's a 4/4 black Zombie Snake Druid with no mana cost. Eternalize only as a
//! sorcery.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "If you control a creature with power 4 or greater."
const FEROCIOUS: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[
        creature(),
        yours(),
        power_at_least(4),
    ]))),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::FanaticOfRhonas
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::tap_for_mana(ManaSet::of(ManaColor::Green, 4)).only_if(&FEROCIOUS),
        Ability::eternalize(mana("{2}{G}{G}"), 0),
    ])
    .flavor_words(&[FlavorWord::new(1, "Ferocious")])
    .excepts(&[ETERNALIZED])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FANATIC: &str = Card::FanaticOfRhonas;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The ferocious ability of Fanatic of Rhonas adds four green mana")
            .battlefield(P0, &[FANATIC, Card::CrawWurm])
            .actions(&[ME.activates(FANATIC, 1), ME.mana(ManaColor::Green, 4)]),
        Scenario::new("Fanatic of Rhonas may still add one green mana beside a large creature")
            .battlefield(P0, &[FANATIC, Card::CrawWurm])
            .actions(&[ME.activates(FANATIC, 0), ME.mana(ManaColor::Green, 1)]),
    ];
}
