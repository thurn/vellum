// Generated from the card store by `just card header`: notes go below the end marker.
//! Kitsune Mystic {3}{W}
//! Creature — Fox Wizard, 2/3
//!
//! At the beginning of the end step, if this creature is enchanted by two or more Auras, flip it.
//!
//! Autumn-Tail, Kitsune Sage
//! Legendary Creature — Fox Wizard, 4/5
//!
//! {1}: Attach target Aura attached to a creature to another creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::KitsuneMystic,
    PrintedShape::KitsuneMystic,
    &[
        Printed::KitsuneMystic.abilities(&[Ability::triggered(&Trigger::step(
            TurnStep::End,
            Players::EachPlayer,
        ))
        .only_if(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Aura),
                Filter::AttachedTo(&Objects::This),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(2),
        ))
        .effect(&flip(this()))]),
        Printed::AutumnTailKitsuneSage.abilities(&[Ability::activated(Cost::mana(mana("{1}")))
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Subtype(Subtype::Aura),
                Filter::AttachedTo(&permanents(Filter::Types(Types::CREATURE))),
            ])))
            .effect(&sequence(&[
                choose(
                    you(),
                    permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::OneOf(&Objects::AttachedToOf(&target()))),
                        enchantable_by_all(&target()),
                    ])),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                attach(target(), those()),
            ]))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
