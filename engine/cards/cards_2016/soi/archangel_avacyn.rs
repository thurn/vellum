// Generated from the card store by `just card header`: notes go below the end marker.
//! Archangel Avacyn {3}{W}{W}
//! Legendary Creature — Angel, 4/4
//!
//! Flash
//! Flying, vigilance
//! When Archangel Avacyn enters, creatures you control gain indestructible until end of turn.
//! When a non-Angel creature you control dies, transform Archangel Avacyn at the beginning of the
//! next upkeep.
//!
//! Avacyn, the Purifier
//! Legendary Creature — Angel, 6/5
//!
//! Flying
//! When this creature transforms into Avacyn, the Purifier, it deals 3 damage to each other
//! creature and each opponent.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A non-Angel creature you control dies".
const NON_ANGEL_DIES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Subtype(Subtype::Angel)),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = card_with_shape(
    Card::ArchangelAvacyn,
    PrintedShape::ArchangelAvacyn,
    &[
        Printed::ArchangelAvacyn
            .keywords(
                Keywords::FLASH
                    .union(Keywords::FLYING)
                    .union(Keywords::VIGILANCE),
            )
            .abilities(&[
                when_enters(&modify(
                    permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])),
                    &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                    Duration::EndOfTurn,
                )),
                Ability::triggered(&NON_ANGEL_DIES).effect(&delay(2)),
                Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer).next())
                    .effect(&transform(this())),
            ]),
        Printed::AvacynThePurifier
            .keywords(Keywords::FLYING)
            .abilities(&[Ability::triggered(&Trigger::of(
                TriggerEvent::Transforms,
                vellum_card::Subject::This,
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Both(
                    each_opponent(),
                    Objects::Other(&permanents(Filter::Types(Types::CREATURE))),
                ),
                amount: Amount::Fixed(3),
            })])
            .wordings(&[Wording::of(0).refers(&[(1, Reference::Name), (2, Reference::It)])]),
    ],
);
