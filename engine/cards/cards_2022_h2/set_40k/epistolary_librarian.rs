// Generated from the card store by `just card header`: notes go below the end marker.
//! Epistolary Librarian {2}{W}{U}
//! Creature — Astartes Wizard, 3/4
//!
//! Veil of Time — Whenever this creature attacks, you may cast a spell with mana value X or less
//! from your hand without paying its mana cost, where X is the number of attacking creatures.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ATTACKING_CREATURES: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Attacking,
])));

pub static CARD: CardDef = Printed::EpistolaryLibrarian
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .where_x()
        .effect(&may_cast_on(
            you(),
            cards_in(Zone::Hand, &you(), Filter::Any),
            &const {
                CastTerms::FREE.spells(
                    const {
                        &Filter::stat(
                            Stat::ManaValue,
                            Comparison::AtMost,
                            StatValue::Amount(&ATTACKING_CREATURES),
                        )
                    },
                )
            },
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .flavor_words(&[FlavorWord::new(0, "Veil of Time")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const AXE: &str = Card::LavaAxe;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Epistolary Librarian attacking alone offers no spell with mana value over 1",
    )
    .interaction(&[AXE])
    .hand(P0, &[AXE])
    .battlefield(P0, &[Card::EpistolaryLibrarian])
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(Card::EpistolaryLibrarian),
        advance_to(1, TurnStep::PostcombatMain),
        THEM.life(17),
        ME.has(Zone::Hand, AXE, 1),
    ])];
}
