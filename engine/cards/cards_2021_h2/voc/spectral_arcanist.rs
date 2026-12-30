// Generated from the card store by `just card header`: notes go below the end marker.
//! Spectral Arcanist {3}{U}
//! Creature — Spirit Wizard, 3/2
//!
//! Flying
//! When this creature enters, you may cast an instant or sorcery spell with mana value less than or
//! equal to the number of Spirits you control from a graveyard without paying its mana cost. If
//! that spell would be put into a graveyard, exile it instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const INSTANT_OR_SORCERY: Filter = instant_or_sorcery();
const SPIRITS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Spirit),
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::SpectralArcanist
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&Effect::MayCast {
        player: you(),
        card: cards_in(Zone::Graveyard, &Players::EachPlayer, Filter::Any),
        // The kind and the limit are read of the spell cast, not the card (see CR 601.3e).
        terms: &const { CastTerms::FREE.exiled_instead().spells(&INSTANT_OR_SORCERY) },
        free_below: Some(Amount::Plus(1, &SPIRITS)),
        copy: false,
        face: CastFace::Up,
        within_x: false,
        any_number: false,
        instead: None,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ARCANIST: &str = Card::SpectralArcanist;
    const OUST: &str = Prop::Sorcery;
    const COUNTER: &str = Prop::Instant;
    const GIANT: &str = Card::BonecrusherGiant;
    const SPIRIT: &str = Prop::Flier;
    const WOLF: &str = Prop::GreenWhiteCreature;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Spectral Arcanist casts from an opponent's graveyard and exiles the spell")
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    SPIRIT,
                ],
            )
            .hand(P0, &[ARCANIST])
            .graveyard(P1, &[OUST, COUNTER])
            .battlefield(P1, &[WOLF])
            .actions(&[
                ME.casts(ARCANIST),
                Resolve,
                Resolve,
                ME.chooses(DecisionKind::CastOffer, OUST),
                ME.targets(WOLF),
                Resolve,
                THEM.has(Zone::Exile, OUST, 1),
                THEM.has(Zone::Graveyard, COUNTER, 1),
                THEM.controls(WOLF, 0),
            ]),
        Scenario::new("Spectral Arcanist casts the instant half of a creature card")
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    SPIRIT,
                ],
            )
            .hand(P0, &[ARCANIST])
            .graveyard(P0, &[GIANT])
            .interaction(&[GIANT])
            .actions(&[
                ME.casts(ARCANIST),
                Resolve,
                Resolve,
                ME.chooses(DecisionKind::CastOffer, GIANT),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(18),
                ME.has(Zone::Exile, GIANT, 1),
            ]),
    ];
}
