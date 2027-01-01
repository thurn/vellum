// Generated from the card store by `just card header`: notes go below the end marker.
//! Break the Ice {B}{B}
//! Sorcery
//!
//! Destroy target land that is snow or could produce {C}.
//! Overload {4}{B}{B} (You may cast this spell for its overload cost. If you do, change "target" in
//! its text to "each.")
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SNOW_OR_COLORLESS_LAND: Filter = Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::AnyOf(&[
        Filter::Supertypes(Supertypes::SNOW),
        Filter::CouldProduceColorless,
    ]),
]);

pub static CARD: CardDef = Printed::BreakTheIce
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                SNOW_OR_COLORLESS_LAND,
            ))
            .effect(&destroy(target())),
        Ability::spell().effect(&destroy(permanents(SNOW_OR_COLORLESS_LAND))),
    ])
    .casting(&[CastingOption::overload(mana("{4}{B}{B}"), 1)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPELL: &str = Card::BreakTheIce;
    const GARRISON: &str = Card::BorosGarrison;
    const CITY: &str = Card::CityOfShadows;

    pub const SCENARIOS: &[Scenario] = &[
        // What replaces the mana of a land counts (see CR 106.7): {R}{W} would become {C}.
        Scenario::new("Break the Ice targets Boros Garrison beside Damping Sphere")
            .interaction(&[GARRISON, Card::DampingSphere])
            .battlefield(P0, &[Card::Swamp, Card::Swamp])
            .battlefield(P1, &[GARRISON, Card::DampingSphere])
            .hand(P0, &[SPELL])
            .actions(&[
                ME.casts(SPELL),
                Resolve,
                THEM.has(Zone::Graveyard, GARRISON, 1),
            ]),
        Scenario::new("Break the Ice targets City of Shadows with a storage counter")
            .interaction(&[CITY])
            .battlefield(P0, &[Card::Swamp, Card::Swamp])
            .permanents(
                P1,
                &[Permanent::new(CITY).counters(CounterKind::Storage, 1)],
            )
            .hand(P0, &[SPELL])
            .actions(&[
                ME.casts(SPELL),
                Resolve,
                THEM.has(Zone::Graveyard, CITY, 1),
            ]),
        // City of Shadows would add no mana, and nothing replaces the Garrison's.
        Scenario::new("Break the Ice overloaded spares lands that would add no {C} now")
            .interaction(&[CITY, GARRISON, Card::AncientTomb])
            .battlefield(P0, &[Card::Swamp; 6])
            .battlefield(P1, &[CITY, GARRISON, Card::AncientTomb])
            .hand(P0, &[SPELL])
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: SPELL,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                Resolve,
                THEM.controls(CITY, 1),
                THEM.controls(GARRISON, 1),
                THEM.has(Zone::Graveyard, Card::AncientTomb, 1),
            ]),
    ];
}
