// Generated from the card store by `just card header`: notes go below the end marker.
//! Unquenchable Thirst {1}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, if you control a Desert or there is a Desert card in your graveyard, tap
//! enchanted creature.
//! Enchanted creature doesn't untap during its controller's untap step.
// End of the generated card header.
// Phase draft f3693762cf1a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnquenchableThirst
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Any(&[
                Condition::Compare(
                    Amount::Count(&Objects::All {
                        zone: Zone::Battlefield,
                        filter: Filter::All(&[
                            Filter::Subtype(Subtype::Desert),
                            Filter::Whose(&Players::You),
                            Filter::InZone(Zone::Battlefield),
                        ]),
                    }),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                Condition::Compare(
                    Amount::Count(&cards_in(
                        Zone::Graveyard,
                        &Players::You,
                        Filter::Subtype(Subtype::Desert),
                    )),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
            ]))
            .effect(&Effect::Tap(Objects::AttachedTo)),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::AttachedTo),
            when: When::Never,
        }),
    ])
    .card();
