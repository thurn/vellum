// Generated from the card store by `just card header`: notes go below the end marker.
//! Saruman of Many Colors {3}{W}{U}{B}
//! Legendary Creature — Avatar Wizard, 5/4
//!
//! Ward—Discard an enchantment, instant, or sorcery card.
//! Whenever you cast your second spell each turn, each opponent mills two cards. When one or more
//! cards are milled this way, exile target enchantment, instant, or sorcery card with equal or
//! lesser mana value than that spell from an opponent's graveyard. Copy the exiled card. You may
//! cast the copy without paying its mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Enchantment, instant, or sorcery card".
const SPELL: Filter = Filter::Types(
    Types::ENCHANTMENT
        .union(Types::INSTANT)
        .union(Types::SORCERY),
);

pub static CARD: CardDef = Printed::SarumanOfManyColors
    .abilities(&[
        Ability::ward(Cost::of_parts(&[CostPart::discard(SPELL)])),
        Ability::triggered(
            &Trigger::casts(Players::You, Filter::Any).numbered(CastNumber::ByCaster(2)),
        )
        .effect(&sequence(&[
            mill(each_opponent(), 2),
            reflexive_carrying_objects(Condition::Did, 2, &Objects::TriggeredOn),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    SPELL,
                    Filter::Owned(&Players::EachOpponent),
                    Filter::Stat {
                        stat: Stat::ManaValue,
                        cmp: Comparison::AtMost,
                        value: StatValue::Amount(&Amount::ManaValue(Objects::Carried)),
                    },
                ]),
            ))
            .effect(&sequence(&[
                exile(target()),
                may_cast_copy_free(you(), those()),
            ])),
    ])
    .card();
