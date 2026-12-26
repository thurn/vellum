// Generated from the card store by `just card header`: notes go below the end marker.
//! Runed Crown {3}
//! Artifact — Equipment
//!
//! When this Equipment enters, you may search your library, hand, and/or graveyard for a Rune card
//! and put it onto the battlefield attached to this Equipment. If you search your library this way,
//! shuffle.
//! Equipped creature gets +1/+1.
//! Equip {2}
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RunedCrown
    .abilities(&[
        when_enters(&may(
            you(),
            &Effect::SearchZones {
                searcher: Players::You,
                owner: &Players::You,
                zones: &[Zone::Graveyard, Zone::Hand, Zone::Library],
                filter: Filter::Subtype(Subtype::Rune),
                count: Amount::Fixed(1),
                found: Found::OntoBattlefieldAttachedToThis,
                either: true,
            },
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CROWN: &str = Card::RunedCrown;
    const RUNE: &str = Card::RuneOfSustenance;
    const LANDS: &[&str] = &[Card::Plains, Card::Plains, Card::Plains];
    /// Search the graveyard, the hand and the library.
    const EVERYWHERE: Action = ME.answers(DecisionKind::Mode, Pick::Number { n: 4 });

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a Rune from the library enters attached to the Crown")
            .interaction(&[RUNE])
            .hand(P0, &[CROWN])
            .battlefield(P0, LANDS)
            .library(P0, &[RUNE, Card::Plains])
            .actions(&[
                ME.casts(CROWN),
                Resolve,
                Resolve,
                ME.yes(),
                EVERYWHERE,
                ME.picks_up_to(RUNE),
                ME.controls(RUNE, 1),
                ME.has(Zone::Library, RUNE, 0),
            ]),
        Scenario::new("a Rune from the hand enters attached to the Crown")
            .interaction(&[RUNE])
            .hand(P0, &[CROWN, RUNE])
            .battlefield(P0, LANDS)
            .library(P0, &[Card::Plains, Card::Plains])
            .actions(&[
                ME.casts(CROWN),
                Resolve,
                Resolve,
                ME.yes(),
                EVERYWHERE,
                ME.picks_up_to(RUNE),
                ME.controls(RUNE, 1),
                ME.has(Zone::Hand, RUNE, 0),
            ]),
    ];
}
