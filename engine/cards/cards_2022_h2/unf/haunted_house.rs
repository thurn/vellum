// Generated from the card store by `just card header`: notes go below the end marker.
//! Haunted House
//! Artifact — Attraction
//!
//! Visit — Return target creature card from your graveyard to the battlefield. It gains haste.
//! Exile it at the beginning of your next end step.
// End of the generated card header.
// Provisional (proof, no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HauntedHouse
    .abilities(&[
        visit(&sequence(&[
            return_to_battlefield(target()),
            modify(
                those(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::Indefinite,
            ),
            delay_with(1, those()),
        ]))
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Owned(&Players::You)]),
        )),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You).next())
            .effect(&exile(Objects::Carried)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HOUSE: &str = Card::HauntedHouse;
    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Haunted House returns a creature and exiles it at your next end step")
            .battlefield(P0, &[HOUSE])
            .graveyard(P0, &[Prop::Vanilla, Prop::Flier])
            .visits(P0, 6)
            .actions(&[
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(1, TurnStep::End),
                ME.controls(Prop::Vanilla, 1),
                Resolve,
                ME.has(Zone::Exile, Prop::Vanilla, 1),
                ME.has(Zone::Graveyard, Prop::Flier, 1),
            ]),
        Scenario::new("Haunted House with no creature card does nothing")
            .battlefield(P0, &[HOUSE])
            .visits(P0, 6)
            .actions(&[ME.controls(HOUSE, 1)]),
    ];
}
