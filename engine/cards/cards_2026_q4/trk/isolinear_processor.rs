// Generated from the card store by `just card header`: notes go below the end marker.
//! Isolinear Processor {2}
//! Artifact
//!
//! {T}: Add {C}. Spend this mana only to cast an artifact spell or activate an ability of an
//! artifact source.
//! {2}, {T}: Draw a card, then discard a card.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IsolinearProcessor
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)).spent_only(&ManaRestriction {
            cast: Filter::Types(Types::ARTIFACT),
            from: ZoneSet::ALL,
            also: AlsoPays::AbilitiesOfSources(&Filter::Types(Types::ARTIFACT)),
            rider: None,
        }),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Then])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PROCESSOR: &str = Card::IsolinearProcessor;
    const EQUIPMENT: &str = Prop::Equipment;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("its mana casts an artifact spell")
        .battlefield(P0, &[PROCESSOR])
        .hand(P0, &[EQUIPMENT])
        .actions(&[ME.casts(EQUIPMENT), Resolve, ME.controls(EQUIPMENT, 1)])];
}
