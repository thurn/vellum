// Generated from the card store by `just card header`: notes go below the end marker.
//! Calix, Guided by Fate {1}{G}{W}
//! Legendary Enchantment Creature — Human Druid, 2/2
//!
//! Constellation — Whenever Calix or another enchantment you control enters, put a +1/+1 counter on
//! target creature.
//! Whenever Calix or an enchanted creature you control deals combat damage to a player, you may
//! create a token that's a copy of a nonlegendary enchantment you control. Do this only once each
//! turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

const YOUR_ENCHANTMENT: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ])),
);

const HITS: Trigger = Trigger::deals_damage(
    Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Enchanted { ours: false },
        Filter::Whose(&Players::You),
    ])),
    Dealing::Combat,
    DealtTo::Player,
);

const NONLEGENDARY_ENCHANTMENT: Filter = Filter::All(&[
    Filter::Types(Types::ENCHANTMENT),
    Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY)),
    Filter::Whose(&Players::You),
]);

pub static CARD: CardDef = Printed::CalixGuidedByFate
    .abilities(&[
        Ability::triggered(&YOUR_ENCHANTMENT)
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::triggered(&HITS)
            .do_only_once_each_turn()
            .effect(&may(
                you(),
                &sequence(&[
                    choose(
                        you(),
                        permanents(NONLEGENDARY_ENCHANTMENT),
                        Prompt::new(Purpose::Choose).most(1),
                    ),
                    create_copy(you(), those()),
                ]),
            )),
    ])
    .flavor_words(&[FlavorWord::new(0, "Constellation")])
    .card();
