// Generated from the card store by `just card header`: notes go below the end marker.
//! Chandra, Awakened Inferno {4}{R}{R}
//! Legendary Planeswalker — Chandra, loyalty 6
//!
//! This spell can't be countered.
//! +2: Each opponent gets an emblem with "At the beginning of your upkeep, this emblem deals 1
//! damage to you."
//! −3: Chandra deals 3 damage to each non-Elemental creature.
//! −X: Chandra deals X damage to target creature or planeswalker. If a permanent dealt damage this
//! way would die this turn, exile it instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static EMBLEM: CardDef = card(
    "Chandra, Awakened Inferno Emblem",
    &[Face::EMPTY.abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&deal_damage_to(you(), 1)),
    ])],
);

pub static CARD: CardDef = Printed::ChandraAwakenedInferno
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::activated(Cost::loyalty(2)).effect(&get_emblem(each_opponent(), &EMBLEM)),
        Ability::activated(Cost::loyalty(-3)).effect(&Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::All(&[
                creature(),
                Filter::Not(&Filter::Subtype(Subtype::Elemental)),
            ]))),
            amount: Amount::Fixed(3),
        }),
        Ability::activated(Cost::loyalty_x())
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]),
            ))
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::X,
                },
                exile_instead_if_dies_this_turn(those()),
            ])),
    ])
    .card()
    .creating(&[&EMBLEM]);
