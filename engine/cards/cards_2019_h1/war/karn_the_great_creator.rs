// Generated from the card store by `just card header`: notes go below the end marker.
//! Karn, the Great Creator {4}
//! Legendary Planeswalker — Karn, loyalty 5
//!
//! Activated abilities of artifacts your opponents control can't be activated.
//! +1: Until your next turn, up to one target noncreature artifact becomes an artifact creature
//! with power and toughness each equal to its mana value.
//! −2: You may reveal an artifact card you own from outside the game or choose a face-up artifact
//! card you own in exile. Put that card into your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEIR_ARTIFACTS: Filter = Filter::All(&[
    Filter::Types(Types::ARTIFACT),
    Filter::Whose(&Players::EachOpponent),
]);

const NONCREATURE_ARTIFACT: Filter = Filter::All(&[
    Filter::Types(Types::ARTIFACT),
    Filter::Not(&Filter::Types(Types::CREATURE)),
]);

pub static CARD: CardDef = Printed::KarnTheGreatCreator
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::ActivateAbilities {
                sources: AbilitySources::Matching(THEIR_ARTIFACTS),
                mana_abilities: true,
            },
            when: When::Never,
        }),
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                NONCREATURE_ARTIFACT,
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::SetBasePt(
                        &Amount::ManaValue(target()),
                        &Amount::ManaValue(target()),
                    ),
                    Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                ],
                Duration::UntilYourNextTurn,
            )),
        Ability::activated(Cost::loyalty(-2)).effect(&Effect::Bring(Bring::WishOrExile {
            filter: Filter::Types(Types::ARTIFACT),
        })),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KARN: &str = Card::KarnTheGreatCreator;
    const CRYPT: &str = Card::ManaCrypt;
    /// An artifact with an ability that is no mana ability and can be used at any time.
    const TOP: &str = Card::SenseisDiviningTop;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("an opponent's artifact can't be activated")
            .interaction(&[TOP])
            .battlefield(P0, &[KARN])
            .battlefield(P1, &[TOP, Card::Island])
            .actions(&[ME.activates(KARN, 2), THEM.can_activate(TOP, false)]),
        Scenario::new("your own artifact can be activated")
            .interaction(&[TOP])
            .battlefield(P0, &[KARN, TOP, Card::Island])
            .actions(&[ME.can_activate(TOP, true)]),
        Scenario::new("bring in a face-up artifact card from exile")
            .interaction(&[CRYPT])
            .battlefield(P0, &[KARN])
            .exile(P0, &[CRYPT])
            .sideboard(P0, &[Prop::Artifact])
            .actions(&[
                ME.activates(KARN, 2),
                Resolve,
                ME.picks_up_to(CRYPT),
                ME.has(Zone::Hand, CRYPT, 1),
                ME.has(Zone::Hand, Prop::Artifact, 0),
                ME.has(Zone::Exile, CRYPT, 0),
            ]),
        Scenario::new("bring in an artifact card from outside the game")
            .interaction(&[CRYPT])
            .battlefield(P0, &[KARN])
            .exile(P1, &[CRYPT])
            .sideboard(P0, &[Prop::Artifact])
            .actions(&[
                ME.activates(KARN, 2),
                Resolve,
                ME.picks_up_to(Prop::Artifact),
                ME.has(Zone::Hand, Prop::Artifact, 1),
                ME.has(Zone::Hand, CRYPT, 0),
            ]),
    ];
}
