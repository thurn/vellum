// Generated from the card store by `just card header`: notes go below the end marker.
//! Tezzeret, Master of the Bridge {4}{U}{B}
//! Legendary Planeswalker — Tezzeret, loyalty 5
//!
//! Creature and planeswalker spells you cast have affinity for artifacts. (They cost {1} less to
//! cast for each artifact you control.)
//! +2: Tezzeret deals X damage to each opponent, where X is the number of artifacts you control.
//! You gain X life.
//! −3: Return target artifact card from your graveyard to your hand.
//! −8: Exile the top ten cards of your library. Put all artifact cards from among them onto the
//! battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ARTIFACTS_AMONG_THEM: PutOnto = PutOnto {
    objects: matching(&those(), Filter::Types(Types::ARTIFACT)),
    under: None,
    tapped: false,
    linked: false,
    attacking: None,
    counters: &[],
    changed: &[],
    attacking_if: None,
    counters_if: None,
};

pub static CARD: CardDef = Printed::TezzeretMasterOfTheBridge
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
            SpellCost::LessBy(&Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ])))),
        )),
        Ability::activated(Cost::loyalty(2))
            .where_x()
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::Players(each_opponent()),
                    amount: Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Whose(&Players::You),
                    ]))),
                },
                Effect::GainLife {
                    player: you(),
                    amount: Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Whose(&Players::You),
                    ]))),
                },
            ])),
        Ability::activated(Cost::loyalty(-3))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_hand(target())),
        Ability::activated(Cost::loyalty(-8)).effect(&sequence(&[
            exile(Objects::LibraryTop {
                players: &Players::You,
                count: &Amount::Fixed(10),
            }),
            put_onto_battlefield(&ARTIFACTS_AMONG_THEM),
        ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Stop])])
    .card();
