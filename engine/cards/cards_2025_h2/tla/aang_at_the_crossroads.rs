// Generated from the card store by `just card header`: notes go below the end marker.
//! Aang, at the Crossroads {2}{G}{W}{U}
//! Legendary Creature — Human Avatar Ally, 3/3
//!
//! Flying
//! When Aang enters, look at the top five cards of your library. You may put a creature card with
//! mana value 4 or less from among them onto the battlefield. Put the rest on the bottom of your
//! library in a random order.
//! When another creature you control leaves the battlefield, transform Aang at the beginning of the
//! next upkeep.
//!
//! Aang, Destined Savior
//! Legendary Creature — Avatar Ally, 4/4
//!
//! Flying
//! Land creatures you control have vigilance.
//! At the beginning of combat on your turn, earthbend 2. (Target land you control becomes a 0/0
//! creature with haste that's still a land. Put two +1/+1 counters on it. When it dies or is
//! exiled, return it to the battlefield tapped.)
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::AangAtTheCrossroads,
    PrintedShape::AangAtTheCrossroads,
    &[
        Printed::AangAtTheCrossroads
            .keywords(Keywords::FLYING)
            .abilities(&[
                when_enters(&dig_choose(
                    you(),
                    5,
                    &Choose {
                        count: 1,
                        up_to: true,
                        filter: Filter::All(&[creature(), mana_value_at_most(4)]),
                        to: PutTo::Battlefield { tapped: false },
                        different: None,
                    },
                    LibraryRest::Bottom(LibraryOrder::Random),
                )),
                Ability::triggered(&Trigger::of(
                    TriggerEvent::Leaves,
                    vellum_card::Subject::Another(creature_you_control()),
                ))
                .effect(&delay(2)),
                Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer).next())
                    .effect(&transform(this())),
            ]),
        Printed::AangDestinedSavior
            .keywords(Keywords::FLYING)
            .abilities(&[
                Ability::static_ability(&LayerSpec {
                    affected: permanents(Filter::All(&[
                        Filter::Types(Types::LAND),
                        creature(),
                        yours(),
                    ])),
                    condition: None,
                    modifications: &[Modification::AddKeywords(Keywords::VIGILANCE)],
                }),
                Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
                    .target(&earthbend_target())
                    .effect(&earthbend(target(), Amount::Fixed(2))),
            ]),
    ],
);
