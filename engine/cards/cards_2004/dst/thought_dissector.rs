// Generated from the card store by `just card header`: notes go below the end marker.
//! Thought Dissector {4}
//! Artifact
//!
//! {X}, {T}: Target opponent reveals cards from the top of their library until an artifact card or
//! X cards are revealed, whichever comes first. If an artifact card is revealed this way, put it
//! onto the battlefield under your control and sacrifice this artifact. Put the rest of the
//! revealed cards into that player's graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThoughtDissector
    .abilities(
        &[Ability::activated(Cost::of(mana("{X}"), &[CostPart::TAP]))
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                reveal_until_at_most(
                    target_player(),
                    Filter::Types(Types::ARTIFACT),
                    Amount::X,
                    &Revealed::new(
                        PutTo::BattlefieldUnderYours { tapped: false },
                        LibraryRest::Graveyard,
                    ),
                ),
                // "If an artifact card is revealed this way": any card stopped at, whatever
                // the permanent it becomes, as a Cursed Mirror that enters as a creature.
                if_then(
                    Condition::Is(Objects::LastOfThose, Filter::Any),
                    &sacrifice(this()),
                ),
            ]))],
    )
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DISSECTOR: &str = Card::ThoughtDissector;

    const fn dissects(title: &'static str) -> Scenario {
        Scenario::new(title)
            .battlefield(P0, &[DISSECTOR, Card::Island, Card::Island, Card::Island])
            .library(
                P1,
                &[Card::Island, Card::Forest, Prop::Artifact, Card::Plains],
            )
    }

    pub const SCENARIOS: &[Scenario] = &[
        dissects("Thought Dissector stops after X cards").actions(&[
            ME.activates(DISSECTOR, 0),
            ME.x(2),
            Resolve,
            THEM.has(Zone::Graveyard, Card::Island, 1),
            THEM.has(Zone::Graveyard, Card::Forest, 1),
            THEM.has(Zone::Library, Prop::Artifact, 1),
            ME.controls(DISSECTOR, 1),
        ]),
        dissects("Thought Dissector takes the artifact card and is sacrificed").actions(&[
            ME.activates(DISSECTOR, 0),
            ME.x(3),
            Resolve,
            ME.controls(Prop::Artifact, 1),
            ME.has(Zone::Graveyard, DISSECTOR, 1),
            THEM.has(Zone::Graveyard, Card::Island, 1),
            THEM.has(Zone::Library, Card::Plains, 1),
        ]),
        // The artifact card enters as a copy of a creature, and was revealed all the same.
        dissects("Thought Dissector is sacrificed for an artifact that enters as a creature")
            .interaction(&[Card::CursedMirror])
            .library(P1, &[Card::CursedMirror, Card::Plains])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.activates(DISSECTOR, 0),
                ME.x(1),
                Resolve,
                ME.picks_up_to(Prop::Vanilla),
                ME.controls(Prop::Vanilla, 1),
                ME.has(Zone::Graveyard, DISSECTOR, 1),
            ]),
    ];
}
