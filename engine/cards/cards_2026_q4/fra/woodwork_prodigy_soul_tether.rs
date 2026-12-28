// Generated from the card store by `just card header`: notes go below the end marker.
//! Woodwork Prodigy {2}{R/G}
//! Creature — Cat Druid, 3/3
//!
//! At the beginning of your upkeep, if this creature isn't prepared, it becomes prepared. (While
//! it's prepared, you may cast a copy of its spell. Doing so unprepares it.)
//!
//! Soul Tether {2}{R/G}
//! Sorcery
//!
//! Create a Heartwood token. (It's a red and green artifact with "{T}: Add {R} or {G}.")
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::HEARTWOOD;

/// "At the beginning of your upkeep, if this creature isn't prepared, it becomes prepared."
const PREPARES: Ability = Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
    .only_if(&Condition::Not(&Condition::Is(this(), prepared())))
    .effect(&prepare(this()));

pub static CARD: CardDef = card_with_shape(
    Card::WoodworkProdigySoulTether,
    PrintedShape::WoodworkProdigy,
    &[
        Printed::WoodworkProdigy
            .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
            .abilities(&[PREPARES]),
        Printed::SoulTether.abilities(&[Ability::spell().effect(&create_tokens(
            you(),
            &HEARTWOOD,
            1,
        ))]),
    ],
)
.creating(&[&HEARTWOOD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SELF: &str = Card::WoodworkProdigySoulTether;
    const TETHER: &str = "Soul Tether";

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .titled("Woodwork Prodigy triggers in your upkeep only while it isn't prepared")
        .battlefield(P0, &[SELF, Card::Forest, Card::Forest, Card::Forest])
        .library(P0, &[Card::Forest, Card::Forest, Card::Forest])
        .library(P1, &[Card::Forest, Card::Forest, Card::Forest])
        .at(2, P1, TurnStep::PrecombatMain)
        .actions(&[
            ME.has(Zone::Exile, TETHER, 0),
            advance_to(3, TurnStep::Upkeep),
            stack(1),
            Resolve,
            ME.has(Zone::Exile, TETHER, 1),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(5, TurnStep::Upkeep),
            stack(0),
            ME.has(Zone::Exile, TETHER, 1),
            advance_to(5, TurnStep::PrecombatMain),
            ME.casts_face(TETHER, FaceIx::BACK),
            Resolve,
            ME.has(Zone::Exile, TETHER, 0),
            ME.controls("Heartwood Token", 1),
            advance_to(5, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(7, TurnStep::Upkeep),
            stack(1),
        ])];
}
