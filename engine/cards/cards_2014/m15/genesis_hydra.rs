// Generated from the card store by `just card header`: notes go below the end marker.
//! Genesis Hydra {X}{G}{G}
//! Creature — Plant Hydra, 0/0
//!
//! When you cast this spell, reveal the top X cards of your library. You may put a nonland
//! permanent card with mana value X or less from among them onto the battlefield. Then shuffle the
//! rest into your library.
//! This creature enters with X +1/+1 counters on it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static NONLAND_PERMANENT: Choose = Choose {
    count: 1,
    up_to: true,
    filter: Filter::All(&[
        nonland(),
        Filter::Types(Types::PERMANENT),
        mana_value_at_most_x(),
    ]),
    to: PutTo::Battlefield { tapped: false },
    different: None,
};

pub static CARD: CardDef = Printed::GenesisHydra
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .effect(&Effect::Dig {
                player: you(),
                library: None,
                look: Amount::X,
                take: Taken::ChooseRevealed(&NONLAND_PERMANENT),
                top: 0,
                top_optional: false,
                rest: LibraryRest::Shuffled,
            }),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::X,
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
