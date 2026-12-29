// Generated from the card store by `just card header`: notes go below the end marker.
//! Mizzix's Mastery {3}{R}
//! Sorcery
//!
//! Exile target card that's an instant or sorcery from your graveyard. For each card exiled this
//! way, copy it, and you may cast the copy without paying its mana cost. Exile Mizzix's Mastery.
//! Overload {5}{R}{R}{R} (You may cast this spell for its overload cost. If you do, change "target"
//! in its text to "each.")
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const INSTANT_OR_SORCERY: Filter = instant_or_sorcery();

pub static CARD: CardDef = Printed::MizzixsMastery
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                INSTANT_OR_SORCERY,
                yours(),
            ])))
            .effect(&sequence(&[
                exile(target()),
                Effect::Keyword(&KeywordEffect::CopyEachAndOfferCast(those())),
                exile(this()),
            ])),
        Ability::spell().effect(&sequence(&[
            exile(cards_in(Zone::Graveyard, &you(), INSTANT_OR_SORCERY)),
            Effect::Keyword(&KeywordEffect::CopyEachAndOfferCast(those())),
            exile(this()),
        ])),
    ])
    .casting(&[CastingOption::overload(mana("{5}{R}{R}{R}"), 1)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MASTERY: &str = Card::MizzixsMastery;
    const SORCERY: &str = Prop::Sorcery;
    const REMOVAL: &str = Prop::Removal;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Mizzix's Mastery normal cast exiles target, casts its copy, exiles itself")
            .battlefield(P0, &[Card::Mountain; 4])
            .hand(P0, &[MASTERY])
            .graveyard(P0, &[SORCERY])
            .battlefield(P1, &[Prop::GreenCreature])
            .library(P0, &[Card::Mountain])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                ME.casts(MASTERY),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, SORCERY),
                Resolve,
                THEM.controls(Prop::GreenCreature, 0),
                THEM.life(23),
                ME.has(Zone::Exile, SORCERY, 1),
                ME.has(Zone::Exile, MASTERY, 1),
                ME.has(Zone::Graveyard, MASTERY, 0),
            ]),
        Scenario::new("Mizzix's Mastery overloaded casts copies of each instant and sorcery")
            .battlefield(P0, &[Card::Mountain; 8])
            .hand(P0, &[MASTERY])
            .graveyard(P0, &[SORCERY, REMOVAL])
            .battlefield(P1, &[Prop::GreenCreature, Prop::Vanilla])
            .library(P0, &[Card::Mountain])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: MASTERY,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                Resolve,
                ME.chooses(DecisionKind::CastOffer, SORCERY),
                ME.targets(Prop::GreenCreature),
                ME.chooses(DecisionKind::CastOffer, REMOVAL),
                ME.targets(Prop::Vanilla),
                Resolve,
                Resolve,
                THEM.controls(Prop::GreenCreature, 0),
                THEM.controls(Prop::Vanilla, 0),
                THEM.has(Zone::Hand, Prop::Vanilla, 1),
                THEM.life(23),
                ME.has(Zone::Exile, SORCERY, 1),
                ME.has(Zone::Exile, REMOVAL, 1),
                ME.has(Zone::Exile, MASTERY, 1),
                ME.has(Zone::Graveyard, MASTERY, 0),
            ]),
    ];
}
