// Generated from the card store by `just card header`: notes go below the end marker.
//! Tezzeret, Betrayer of Flesh {2}{U}{U}
//! Legendary Planeswalker — Tezzeret, loyalty 4
//!
//! The first activated ability of an artifact you activate each turn costs {2} less to activate.
//! +1: Draw two cards. Then discard two cards unless you discard an artifact card.
//! −2: Target artifact becomes an artifact creature. If it isn't a Vehicle, it has base power and
//! toughness 4/4.
//! −6: You get an emblem with "Whenever an artifact you control becomes tapped, draw a card."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

/// "The first activated ability of an artifact you activate each turn costs {2} less to activate."
/// It says nothing of mana abilities, so one of those can be the first.
const FIRST_COSTS_LESS: RuleChange = RuleChange::ability_costs(
    Players::You,
    AbilityCost {
        sources: AbilityCost::OF_ARTIFACTS,
        mana_abilities: true,
        less: 2,
        min_mana: 0,
        more: 0,
        only: CostedAbilities::FirstEachTurn,
        targeting: None,
    },
);

const TRIGGER_0: Trigger = Trigger::becomes_tapped(vellum_card::Subject::A(Filter::All(&[
    Filter::Types(Types::ARTIFACT),
    Filter::Whose(&Players::You),
])));
pub static EMBLEM: CardDef = card(
    "Tezzeret, Betrayer of Flesh Emblem",
    &[Face::EMPTY.abilities(&[Ability::triggered(&TRIGGER_0).effect(&draw(you(), 1))])],
);

pub static CARD: CardDef = Printed::TezzeretBetrayerOfFlesh
    .abilities(&[
        Ability::rule_change(&FIRST_COSTS_LESS),
        Ability::activated(Cost::loyalty(1)).effect(&sequence(&[
            draw(you(), 2),
            unless(
                &discard(you(), 2),
                you(),
                Cost::part(&CostPart::discard(Filter::Types(Types::ARTIFACT))),
            ),
        ])),
        Ability::activated(Cost::loyalty(-2))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::AddTypes(
                        Types::ARTIFACT.union(Types::CREATURE),
                    )],
                    Duration::Indefinite,
                ),
                if_then(
                    Condition::Not(&Condition::Is(
                        Objects::Target(SpecIx::new(0)),
                        Filter::Subtype(Subtype::Vehicle),
                    )),
                    &modify(
                        target(),
                        &[Modification::SetBasePt(
                            &Amount::Fixed(4),
                            &Amount::Fixed(4),
                        )],
                        Duration::Indefinite,
                    ),
                ),
            ])),
        Ability::activated(Cost::loyalty(-6)).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .wordings(&[Wording::of(2).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&EMBLEM]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TEZZERET: &str = Card::TezzeretBetrayerOfFlesh;
    const SIGNET: &str = Card::DimirSignet;
    const GOBLIN: &str = Card::BurnoutBashtronaut;

    pub const SCENARIOS: &[Scenario] = &[
        // "Notably, this does not exclude mana abilities." (2022-02-18)
        Scenario::new("a Signet's mana ability costs {2} less as the first of the turn")
            .interaction(&[SIGNET, GOBLIN])
            .battlefield(P0, &[TEZZERET, SIGNET, GOBLIN])
            .actions(&[
                ME.activates(GOBLIN, 1),
                Resolve,
                ME.pt(GOBLIN, 2, 1),
                ME.tapped(SIGNET, 1),
            ]),
    ];
}
