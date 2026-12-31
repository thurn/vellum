// Generated from the card store by `just card header`: notes go below the end marker.
//! Founding the Third Path {1}{U}
//! Enchantment — Saga
//!
//! Read ahead (Choose a chapter and start with that many lore counters. Add one after your draw
//! step. Skipped chapters don't trigger. Sacrifice after III.)
//! I — You may cast an instant or sorcery spell with mana value 1 or 2 from your hand without
//! paying its mana cost.
//! II — Target player mills four cards.
//! III — Exile target instant or sorcery card from your graveyard. Copy it. You may cast the copy.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// "An instant or sorcery spell with mana value 1 or 2": both the types and the lower bound are
// read off the spell that would be cast, not the card (see CR 601.3e), and `free_below` below
// reads the upper bound off it too.
static SPELL: Filter = Filter::All(&[
    Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
    mana_value_at_least(1),
]);

pub static CARD: CardDef = Printed::FoundingTheThirdPath
    .keywords(Keywords::READ_AHEAD)
    .abilities(&[
        Ability::chapter(1).effect(&Effect::MayCast {
            player: you(),
            card: cards_in(Zone::Hand, &you(), Filter::Any),
            terms: &CastTerms::FREE.spells(&SPELL),
            free_below: Some(Amount::Fixed(3)),
            copy: false,
            face: CastFace::Up,
            within_x: false,
            any_number: false,
            instead: None,
        }),
        Ability::chapter(2)
            .target(&TargetSpec::player())
            .effect(&mill(target_player(), 4)),
        Ability::chapter(3)
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
                Filter::Whose(&Players::You),
            ])))
            .effect(&sequence(&[
                exile(target()),
                Effect::MayCast {
                    player: you(),
                    card: those(),
                    terms: &CastTerms::PLAIN,
                    free_below: None,
                    copy: true,
                    face: CastFace::Up,
                    within_x: false,
                    any_number: false,
                    instead: None,
                },
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FOUNDING: &str = Card::FoundingTheThirdPath;

    pub const SCENARIOS: &[Scenario] = &[
        // Ancestral Vision has no mana cost, so its mana value is 0.
        Scenario::new("chapter I casts a spell of mana value 1, not one of mana value 0")
            .interaction(&[Card::AncestralVision])
            .hand(P0, &[FOUNDING, Card::AncestralVision, Prop::Sorcery])
            .battlefield(P1, &[Prop::Vanilla])
            .library(P1, &[Card::Island; 4])
            .battlefield(P0, &[Card::Island; 2])
            .library(P0, &[Card::Island; 4])
            .actions(&[
                ME.casts(FOUNDING),
                Resolve,
                ME.starts_on_chapter(1),
                ME.chooses(DecisionKind::CastOffer, Prop::Sorcery),
                Resolve,
                ME.has(Zone::Hand, Card::AncestralVision, 1),
                ME.has(Zone::Graveyard, Prop::Sorcery, 1),
                ME.tapped(Card::Island, 2),
            ]),
    ];
}
