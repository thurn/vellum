// Generated from the card store by `just card header`: notes go below the end marker.
//! Moratorium Stone {1}
//! Artifact
//!
//! {2}, {T}: Exile target card from a graveyard.
//! {2}{W}{B}, {T}, Sacrifice this artifact: Exile target nonland card from a graveyard, all other
//! cards from graveyards with the same name as that card, and all permanents with that name.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THAT: Objects = target();
const IN_GRAVEYARDS: Objects = cards_in(
    Zone::Graveyard,
    &Players::EachPlayer,
    Filter::SameNameAs(&THAT),
);
const ON_BATTLEFIELD: Objects = permanents(Filter::SameNameAs(&THAT));

pub static CARD: CardDef = Printed::MoratoriumStone
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
            .effect(&exile(target())),
        Ability::activated(Cost::of(
            mana("{2}{W}{B}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .target(&TargetSpec::one(TargetKind::GraveyardCard, nonland()))
        .effect(&exile(Objects::And(&IN_GRAVEYARDS, &ON_BATTLEFIELD))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const STONE: &str = Card::MoratoriumStone;
    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Moratorium Stone exiles the name from every graveyard and the battlefield",
    )
    .battlefield(
        P0,
        &[STONE, Card::Plains, Card::Plains, Card::Swamp, Card::Swamp],
    )
    .battlefield(P1, &[BEARS])
    .graveyard(P0, &[BEARS])
    .graveyard(P1, &[BEARS])
    .actions(&[
        ME.activates(STONE, 1),
        ME.targets(BEARS),
        Resolve,
        ME.has(Zone::Graveyard, BEARS, 0),
        THEM.has(Zone::Graveyard, BEARS, 0),
        THEM.has(Zone::Battlefield, BEARS, 0),
        ME.has(Zone::Exile, BEARS, 1),
        THEM.has(Zone::Exile, BEARS, 2),
    ])];
}
