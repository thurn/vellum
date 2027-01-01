// Generated from the card store by `just card header`: notes go below the end marker.
//! Realmbreaker, the Invasion Tree {3}
//! Legendary Artifact
//!
//! {2}, {T}: Target opponent mills three cards. Put a land card from their graveyard onto the
//! battlefield tapped under your control. It gains "If this land would leave the battlefield, exile
//! it instead of putting it anywhere else."
//! {10}, {T}, Sacrifice Realmbreaker: Search your library for any number of Praetor cards, put them
//! onto the battlefield, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{PickLimit, PutOnto};

static TAPPED_UNDER_YOU: PutOnto = PutOnto {
    tapped: true,
    ..onto_battlefield_under(those(), Players::You)
};

pub static CARD: CardDef = Printed::RealmbreakerTheInvasionTree
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                mill(target_player(), 3),
                Effect::ChooseCards {
                    player: you(),
                    among: cards_in(
                        Zone::Graveyard,
                        &Players::Target(vellum_card::SpecIx::new(0)),
                        land(),
                    ),
                    count: Amount::Fixed(1),
                    limit: PickLimit::Exactly,
                    prompt: Prompt::new(Purpose::Choose),
                },
                put_onto_battlefield(&TAPPED_UNDER_YOU),
                modify(those(), &[Modification::grant(0)], Duration::Indefinite),
            ])),
        Ability::activated(Cost::of(
            mana("{10}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&Effect::Search {
            player: Players::You,
            filter: Filter::Subtype(Subtype::Praetor),
            count: Amount::Fixed(u8::MAX),
            found: Found::OntoBattlefield,
        }),
    ])
    .grants(&[Ability::replacing(&Replacement::THIS_LEAVES_EXILED)])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TREE: &str = Card::RealmbreakerTheInvasionTree;
    const PRISON: &str = Card::ImprisonedInTheMoon;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("a land that lost the ability it gained goes to the graveyard")
                .interaction(&[PRISON, Card::StripMine])
                .hand(P0, &[PRISON])
                .battlefield(
                    P0,
                    &[
                        TREE,
                        Card::StripMine,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .library(P1, &[Prop::Vanilla; 4])
                .graveyard(P1, &[Card::Forest, Card::Mountain])
                .actions(&[
                    ME.activates(TREE, 0),
                    Resolve,
                    ME.picks(Card::Forest),
                    ME.controls(Card::Forest, 1),
                    ME.casts(PRISON),
                    ME.targets(Card::Forest),
                    Resolve,
                    ME.activates(Card::StripMine, 1),
                    ME.targets(Card::Forest),
                    Resolve,
                    THEM.has(Zone::Graveyard, Card::Forest, 1),
                    THEM.has(Zone::Exile, Card::Forest, 0),
                ]),
        ];
}
