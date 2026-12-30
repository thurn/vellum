// Generated from the card store by `just card header`: notes go below the end marker.
//! Ryu, World Warrior {2}{W}
//! Legendary Creature — Human Warrior, 2/4
//!
//! Training (Whenever this creature attacks with another creature with greater power, put a +1/+1
//! counter on this creature.)
//! Hadoken — {4}{R}, {Q}, Discard a card: Ryu, World Warrior deals damage equal to his power to any
//! target. If excess damage was dealt to a creature this way, draw a card. ({Q} is the untap
//! symbol.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

const EXCESS: Amount = Amount::ExcessDamage(target());

pub static CARD: CardDef = Printed::RyuWorldWarrior
    .abilities(&[
        Ability::TRAINING,
        Ability::activated(Cost::of(
            mana("{4}{R}"),
            &[CostPart::UNTAP, CostPart::discard(Filter::Any)],
        ))
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Power(Objects::This),
            },
            if_then(
                Condition::All(&[
                    Condition::Compare(EXCESS, Comparison::AtLeast, Amount::Fixed(1)),
                    Condition::Is(target(), Filter::Types(Types::CREATURE)),
                ]),
                &draw(you(), 1),
            ),
        ])),
    ])
    .flavor_words(&[FlavorWord::new(1, "Hadoken")])
    .card();
