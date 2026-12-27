// Generated from the card store by `just card header`: notes go below the end marker.
//! Spelltwine {5}{U}
//! Sorcery
//!
//! Exile target instant or sorcery card from your graveyard and target instant or sorcery card from
//! an opponent's graveyard. Copy those cards. Cast the copies if able without paying their mana
//! costs. Exile Spelltwine.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BOTH_CARDS: Objects = Objects::And(&target(), &nth_target(1));

pub static CARD: CardDef = Printed::Spelltwine
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::graveyard_card(Filter::All(&[
                instant_or_sorcery(),
                Filter::Whose(&Players::You),
            ])),
            TargetSpec::graveyard_card(Filter::All(&[
                instant_or_sorcery(),
                Filter::Owned(&Players::EachOpponent),
            ])),
        ])
        .effect(&sequence(&[
            exile(BOTH_CARDS),
            cast_copies_free_if_able(you(), those()),
            exile(this()),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPELLTWINE: &str = Card::Spelltwine;

    const SIX_ISLANDS: &[&str] = &[
        Card::Island,
        Card::Island,
        Card::Island,
        Card::Island,
        Card::Island,
        Card::Island,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Spelltwine casts both copies with no way to decline")
            .hand(P0, &[SPELLTWINE])
            .battlefield(P0, SIX_ISLANDS)
            .graveyard(P0, &[Prop::Sorcery])
            .graveyard(P1, &[Prop::Regeneration])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.casts(SPELLTWINE),
                Resolve,
                ME.deciding(DecisionKind::CastOffer, 2),
                ME.chooses(DecisionKind::CastOffer, Prop::Sorcery),
                THEM.life(23),
                THEM.has(Zone::Library, Prop::Vanilla, 1),
                ME.has(Zone::Exile, SPELLTWINE, 1),
                ME.has(Zone::Exile, Prop::Sorcery, 1),
                THEM.has(Zone::Exile, Prop::Regeneration, 1),
            ]),
        // The sorcery's copy has no creature to target, so only the other is cast.
        Scenario::new("Spelltwine casts only the copy that can be cast")
            .hand(P0, &[SPELLTWINE])
            .battlefield(P0, SIX_ISLANDS)
            .graveyard(P0, &[Prop::Sorcery])
            .graveyard(P1, &[Prop::UntargetedSpell])
            .actions(&[
                ME.casts(SPELLTWINE),
                Resolve,
                stack(1),
                ME.has(Zone::Exile, SPELLTWINE, 1),
                ME.has(Zone::Exile, Prop::Sorcery, 1),
            ]),
    ];
}
