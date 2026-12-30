// Generated from the card store by `just card header`: notes go below the end marker.
//! Muad'Dib, Prophet Foretold {G}{U}{R}
//! Legendary Creature — Human Noble Warrior, 3/3
//!
//! You may look at the top card of your library any time.
//! Landfall — Whenever a land you control enters, you may mill a card.
//! Delirium — As long as there are four or more card types among cards in your graveyard, you may
//! play the top card of your library.
// End of the generated card header.
// Provisional (proof, no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LANDFALL: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

const DELIRIUM: Condition = Condition::Compare(
    Amount::CardTypesAmong(&graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(4),
);

pub static CARD: CardDef = Printed::MuaddibProphetForetold
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
            when: When::AsUsual,
        }),
        Ability::triggered(&LANDFALL)
            .landfall()
            .effect(&may(you(), &mill(you(), 1))),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlayLandsFrom(Zone::Library),
            when: When::AsUsual,
        })
        .only_if(&DELIRIUM),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromLibraryTop {
                spells: Filter::Any,
                pay_life: false,
            },
            when: When::AsUsual,
        })
        .only_if(&DELIRIUM)
        .in_paragraph_before(),
    ])
    .flavor_words(&[FlavorWord::new(2, "Delirium")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MUADDIB: &str = Card::MuaddibProphetForetold;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Muad'Dib with delirium plays a land from the top of the library")
                .battlefield(P0, &[MUADDIB])
                .graveyard(
                    P0,
                    &[Prop::Sorcery, Prop::Instant, Prop::Vanilla, Card::Plains],
                )
                .library(P0, &[Card::Forest, Card::Island])
                .actions(&[
                    ME.plays(Card::Forest),
                    ME.controls(Card::Forest, 1),
                    Resolve,
                    ME.no(),
                    ME.has_cards(Zone::Library, 1),
                ]),
        ];
}
