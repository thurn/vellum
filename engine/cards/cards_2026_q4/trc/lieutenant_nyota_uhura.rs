// Generated from the card store by `just card header`: notes go below the end marker.
//! Lieutenant Nyota Uhura {2}{U}
//! Legendary Creature — Human Officer, 2/3
//!
//! Strange new worlds — {4}, {T}: Target opponent exiles the top X cards of their library, where X
//! is the number of differently named lands you control. You may cast an instant or sorcery spell
//! from among them without paying its mana cost. Then that player puts the rest on the bottom of
//! their library in a random order.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LAND_NAMES: Amount =
    Amount::Distinct(Quality::Name, &permanents(Filter::All(&[land(), yours()])));
const INSTANT_OR_SORCERY: Filter = Filter::Types(Types::INSTANT.union(Types::SORCERY));

pub static CARD: CardDef = Printed::LieutenantNyotaUhura
    .abilities(
        &[Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP]))
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                exile(top_of_library_amount(&target_player(), &LAND_NAMES)),
                may_cast_on(
                    you(),
                    Objects::ExiledThisWay,
                    &const { CastTerms::FREE.spells(&INSTANT_OR_SORCERY) },
                ),
                put_into_library(Objects::ExiledThisWay, LibraryPosition::BottomRandom),
            ]))],
    )
    .flavor_words(&[FlavorWord::new(0, "Strange new worlds")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const UHURA: &str = Card::LieutenantNyotaUhura;
    const BOARD: Scenario = Scenario::new("Uhura")
        .battlefield(
            P0,
            &[
                UHURA,
                Card::Island,
                Card::Forest,
                Card::Plains,
                Card::Mountain,
            ],
        )
        .battlefield(P1, &[Prop::GreenCreature])
        .library(P1, &[Prop::Removal, Prop::Vanilla, Card::Island]);
    pub const SCENARIOS: &[Scenario] = &[
        BOARD
            .titled("The cast spell resolves and the rest go to the bottom")
            .actions(&[
                ME.activates(UHURA, 0),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, Prop::Removal),
                Resolve,
                THEM.has(Zone::Hand, Prop::GreenCreature, 1),
                THEM.has(Zone::Graveyard, Prop::Removal, 1),
                THEM.has_cards(Zone::Exile, 0),
                THEM.has_cards(Zone::Library, 2),
            ]),
        BOARD
            .titled("Declining puts every card on the bottom")
            .actions(&[
                ME.activates(UHURA, 0),
                Resolve,
                ME.answers(DecisionKind::CastOffer, Pick::Pass),
                THEM.has_cards(Zone::Exile, 0),
                THEM.has_cards(Zone::Graveyard, 0),
                // Nothing is left to do on your turn, so they have drawn for theirs.
                THEM.has_cards(Zone::Hand, 1),
                THEM.has_cards(Zone::Library, 2),
            ]),
    ];
}
