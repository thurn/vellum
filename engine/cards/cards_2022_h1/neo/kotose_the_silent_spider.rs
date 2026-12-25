// Generated from the card store by `just card header`: notes go below the end marker.
//! Kotose, the Silent Spider {3}{U}{B}
//! Legendary Creature — Human Ninja, 4/4
//!
//! When Kotose enters, exile target card other than a basic land card from an opponent's graveyard.
//! Search that player's graveyard, hand, and library for any number of cards with the same name as
//! that card and exile them. Then that player shuffles. For as long as you control Kotose, you may
//! play one of the exiled cards, and you may spend mana as though it were mana of any color to cast
//! it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THAT_CARD: Objects = target();

const NOT_A_BASIC_LAND_OF_AN_OPPONENT: Filter = Filter::All(&[
    Filter::Not(&Filter::All(&[
        Filter::Supertypes(Supertypes::BASIC),
        land(),
    ])),
    Filter::Owned(&Players::EachOpponent),
]);

pub static CARD: CardDef = Printed::KotoseTheSilentSpider
    .abilities(&[when_enters(&sequence(&[
        exile(THAT_CARD),
        search_zones(
            you(),
            &Players::OwnerOf(THAT_CARD),
            &[Zone::Graveyard, Zone::Hand, Zone::Library],
            Filter::SameNameAs(&THAT_CARD),
            Found::Exile,
        ),
        permit_cast(
            you(),
            Objects::ExiledThisWay,
            Duration::WhileSource(SourceBound::YOU_CONTROL),
            CastTerms::PLAIN.played().any_color().once(),
        ),
    ]))
    .target(&TargetSpec::graveyard_card(NOT_A_BASIC_LAND_OF_AN_OPPONENT))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KOTOSE: &str = Card::KotoseTheSilentSpider;

    const THEIRS: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] = &[
        // Seven lands pay for Kotose and then, with Swamps alone, for a green creature.
        Scenario::new("Kotose's controller casts one of three exiled copies with black mana")
            .hand(P0, &[KOTOSE])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .graveyard(P1, &[THEIRS])
            .hand(P1, &[THEIRS])
            .library(P1, &[THEIRS, Card::Island])
            .actions(&[
                ME.casts(KOTOSE),
                Resolve,
                Resolve,
                ME.picks_up_to(THEIRS),
                ME.picks_up_to(THEIRS),
                THEM.has(Zone::Exile, THEIRS, 3),
                THEM.has(Zone::Hand, THEIRS, 0),
                THEM.has(Zone::Library, THEIRS, 0),
                ME.casts(THEIRS),
                Resolve,
                ME.controls(THEIRS, 1),
                THEM.has(Zone::Exile, THEIRS, 2),
            ]),
    ];
}
