// Generated from the card store by `just card header`: notes go below the end marker.
//! Glacial Dragonhunt {U}{R}
//! Sorcery
//!
//! Draw a card, then you may discard a card. When you discard a nonland card this way, Glacial
//! Dragonhunt deals 3 damage to target creature.
//! Harmonize {4}{U}{R} (You may cast this card from your graveyard for its harmonize cost. You may
//! tap a creature you control to reduce that cost by {X}, where X is its power. Then exile this
//! spell.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The nonland card discarded, if it was one.
const NONLAND_DISCARDED: Objects =
    Objects::Matching(&Objects::Those, Filter::Not(&Filter::Types(Types::LAND)));

pub static CARD: CardDef = Printed::GlacialDragonhunt
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            draw(you(), 1),
            may(
                you(),
                &sequence(&[
                    discard(you(), 1),
                    reflexive(
                        Condition::Compare(
                            Amount::Count(&NONLAND_DISCARDED),
                            Comparison::AtLeast,
                            Amount::Fixed(1),
                        ),
                        1,
                    ),
                ]),
            ),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            }),
    ])
    .casting(&[CastingOption::harmonize(mana("{4}{U}{R}"))])
    .card();
