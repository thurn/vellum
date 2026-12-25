// Generated from the card store by `just card header`: notes go below the end marker.
//! Grasping Shadows {3}{B}
//! Enchantment
//!
//! Whenever a creature you control attacks alone, it gains deathtouch and lifelink until end of
//! turn. Put a dread counter on this enchantment. Then if there are three or more dread counters on
//! it, transform it.
//!
//! Shadows' Lair
//! Land — Cave
//!
//! (Transforms from Grasping Shadows.)
//! {T}: Add {B}.
//! {B}, {T}, Remove a dread counter from this land: You draw a card and you lose 1 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::attacks_alone(
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
    Players::You,
);

pub static CARD: CardDef = card_with_shape(
    Card::GraspingShadows,
    PrintedShape::GraspingShadows,
    &[
        Printed::GraspingShadows.abilities(&[Ability::triggered(&TRIGGER_0).effect(&sequence(&[
            modify(
                that_card(),
                &[Modification::AddKeywords(
                    Keywords::DEATHTOUCH.union(Keywords::LIFELINK),
                )],
                Duration::EndOfTurn,
            ),
            add_counters(this(), CounterKind::Dread, 1),
            if_then(
                Condition::Compare(
                    Amount::Counters(Objects::This, CounterKind::Dread),
                    Comparison::AtLeast,
                    Amount::Fixed(3),
                ),
                &transform(this()),
            ),
        ]))]),
        Printed::ShadowsLair.abilities(&[
            Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
            Ability::activated(Cost::of(
                mana("{B}"),
                &[CostPart::TAP, CostPart::remove(CounterKind::Dread)],
            ))
            .effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)])),
        ]),
    ],
);
