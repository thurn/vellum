// Generated from the card store by `just card header`: notes go below the end marker.
//! Minsc & Boo, Timeless Heroes {2}{R}{G}
//! Legendary Planeswalker — Minsc, loyalty 3
//!
//! When Minsc & Boo enters and at the beginning of your upkeep, you may create Boo, a legendary 1/1
//! red Hamster creature token with trample and haste.
//! +1: Put three +1/+1 counters on up to one target creature with trample or haste.
//! −2: Sacrifice a creature. When you do, Minsc & Boo deals X damage to any target, where X is that
//! creature's power. If the sacrificed creature was a Hamster, draw X cards.
//! Minsc & Boo, Timeless Heroes can be your commander.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

static BOO: CardDef = Token::Boo
    .keywords(Keywords::TRAMPLE.union(Keywords::HASTE))
    .card();
static JOINED_EFFECT_1: Effect = may(you(), &create_tokens(you(), &BOO, 1));

pub static CARD: CardDef = Printed::MinscBooTimelessHeroes
    .abilities(&[
        when_enters(&JOINED_EFFECT_1),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&JOINED_EFFECT_1)
            .in_paragraph_before(),
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::AnyOf(&[
                        Filter::Keywords(Keywords::TRAMPLE),
                        Filter::Keywords(Keywords::HASTE),
                    ]),
                ]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 3)),
        Ability::activated(Cost::loyalty(-2)).effect(&sequence(&[
            sacrifice_chosen(you(), Filter::Types(Types::CREATURE), 1),
            if_else(
                Condition::Is(Objects::Sacrificed, Filter::Subtype(Subtype::Hamster)),
                &reflexive_carrying(Condition::Did, 4, &Amount::Power(Objects::Sacrificed)),
                &reflexive_carrying(Condition::Did, 5, &Amount::Power(Objects::Sacrificed)),
            ),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::any_target())
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::target(SpecIx::new(0)),
                    amount: Amount::Carried,
                },
                Effect::Draw {
                    player: Players::You,
                    count: Amount::Carried,
                },
            ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Carried,
            }),
        Ability::commander_keyword(CommanderKeyword::CanBeYourCommander),
    ])
    .card()
    .creating(&[&BOO]);
