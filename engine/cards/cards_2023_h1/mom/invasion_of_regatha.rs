// Generated from the card store by `just card header`: notes go below the end marker.
//! Invasion of Regatha {2}{R}
//! Battle — Siege, defense 5
//!
//! (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's
//! defeated, exile it, then cast it transformed.)
//! When this Siege enters, it deals 4 damage to another target battle or opponent and 1 damage to
//! up to one target creature.
//!
//! Disciples of the Inferno
//! Creature — Human Monk, 4/4
//!
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! If a noncreature source you control would deal damage to a creature, battle, or opponent, it
//! deals that much damage plus 2 instead.
// End of the generated card header.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = card_with_shape(
    Card::InvasionOfRegatha,
    PrintedShape::InvasionOfRegatha,
    &[
        Printed::InvasionOfRegatha.abilities(&[
            Ability::siege(),
            Ability::triggered(&Trigger::ENTERS)
                .targeting(&[
                    TargetSpec::one(
                        TargetKind::PermanentOrOpponent,
                        Filter::Types(Types::BATTLE),
                    )
                    .other(),
                    TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE)),
                ])
                .effect(&Effect::DealDamageSplit {
                    from: this(),
                    parts: &[
                        (Recipients::target(SpecIx::new(0)), Amount::Fixed(4)),
                        (Recipients::Permanents(nth_target(1)), Amount::Fixed(1)),
                    ],
                }),
        ]),
        Printed::DisciplesOfTheInferno.abilities(&[
            Ability::prowess(),
            Ability::replacing(&damage_plus(
                &DamageMatch {
                    source: Filter::All(&[
                        Filter::Whose(&Players::You),
                        Filter::Not(&Filter::Types(Types::CREATURE)),
                    ]),
                    to: Some(Recipients::Both(
                        Players::EachOpponent,
                        Objects::All {
                            zone: Zone::Battlefield,
                            filter: Filter::AnyOf(&[
                                Filter::Types(Types::CREATURE),
                                Filter::All(&[
                                    Filter::Types(Types::BATTLE),
                                    Filter::Whose(&Players::EachOpponent),
                                ]),
                            ]),
                        },
                    )),
                    combat: None,
                },
                2,
            )),
        ]),
    ],
);
