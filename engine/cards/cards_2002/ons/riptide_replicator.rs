// Generated from the card store by `just card header`: notes go below the end marker.
//! Riptide Replicator {X}{4}
//! Artifact
//!
//! As this artifact enters, choose a color and a creature type.
//! This artifact enters with X charge counters on it.
//! {4}, {T}: Create an X/X creature token of the chosen color and type, where X is the number of
//! charge counters on this artifact.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CREATURE: CardDef = Token::CreatureToken
    .abilities(&[Ability::sized_by_x()])
    .card();

pub static CARD: CardDef = Printed::RiptideReplicator
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(
            ChosenKind::ColorAndCreatureType,
        )),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Charge,
            &Amount::X,
        )),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP])).effect(&Effect::Bring(
            Bring::SizedTokensOfChosen(&SizedTokens {
                player: Players::You,
                token: &CREATURE,
                count: Amount::Fixed(1),
                size: Amount::Counters(Objects::This, CounterKind::Charge),
            }),
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&CREATURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const REPLICATOR: &str = Card::RiptideReplicator;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "The token has the chosen color and type, and a size of the charge counters",
    )
    .interaction(&["Elk Token"])
    .battlefield(P0, &[Card::Mountain; 11])
    .hand(P0, &[REPLICATOR])
    .library(P0, &[Prop::Vanilla])
    .actions(&[
        ME.casts(REPLICATOR),
        ME.x(3),
        Resolve,
        ME.chooses_color(Colors::GREEN),
        ME.chooses_named("Elk"),
        ME.activates(REPLICATOR, 2),
        Resolve,
        ME.token_pt("Elk Token", 3, 3),
        ME.colored(Zone::Battlefield, "Elk Token", Colors::GREEN),
        ME.has_subtype("Elk Token", Subtype::Elk, true),
    ])];
}
