// Generated from the card store by `just card header`: notes go below the end marker.
//! Sidequest: Catch a Fish {2}{W}
//! Enchantment
//!
//! At the beginning of your upkeep, look at the top card of your library. If it's an artifact or
//! creature card, you may reveal it and put it into your hand. If you put a card into your hand
//! this way, create a Food token and transform this enchantment.
//!
//! Cooking Campsite
//! Land
//!
//! {T}: Add {W}.
//! {3}, {T}, Sacrifice an artifact: Put a +1/+1 counter on each creature you control. Activate only
//! as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use crate::tokens::FOOD;

const ARTIFACT_OR_CREATURE: Filter = Filter::Types(Types::ARTIFACT.union(Types::CREATURE));
static FOOD_AND_TRANSFORM: Effect = sequence(&[create_tokens(you(), &FOOD, 1), transform(this())]);
// A card not taken stays on top of the library.
static CATCH: Effect = sequence(&[
    dig_with_top(
        you(),
        1,
        Taken::Choose(&may_reveal_into_hand(ARTIFACT_OR_CREATURE)),
        1,
        LibraryOrder::Any,
    ),
    if_then(Condition::Did, &FOOD_AND_TRANSFORM),
]);

pub static CARD: CardDef = card_with_shape(
    Card::SidequestCatchAFish,
    PrintedShape::SidequestCatchAFish,
    &[
        Printed::SidequestCatchAFish.abilities(&[Ability::triggered(&Trigger::step(
            TurnStep::Upkeep,
            Players::You,
        ))
        .effect(&CATCH)]),
        Printed::CookingCampsite.abilities(&[
            Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
            Ability::activated(Cost::of(
                mana("{3}"),
                &[
                    CostPart::TAP,
                    CostPart::sacrifice(Filter::Types(Types::ARTIFACT)),
                ],
            ))
            .as_a_sorcery()
            .effect(&add_counters(
                permanents(Filter::All(&[creature(), yours()])),
                CounterKind::PlusOne,
                1,
            )),
        ]),
    ],
)
.creating(&[&FOOD]);
