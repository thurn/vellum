// Generated from the card store by `just card header`: notes go below the end marker.
//! Desert's Hold {2}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, if you control a Desert or there is a Desert card in your graveyard, you
//! gain 3 life.
//! Enchanted creature can't attack or block, and its activated abilities can't be activated.
// End of the generated card header.
// Provisional (unread 503488b8767e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DesertsHold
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
            .effect(&gain_life(you(), 3)),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackOrBlock(Objects::AttachedTo),
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::ActivateAbilities {
                sources: AbilitySources::AttachedTo,
                mana_abilities: true,
            },
            when: When::Never,
        })
        .in_paragraph_before(),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .card();
