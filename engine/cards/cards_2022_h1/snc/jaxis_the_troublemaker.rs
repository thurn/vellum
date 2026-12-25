// Generated from the card store by `just card header`: notes go below the end marker.
//! Jaxis, the Troublemaker {3}{R}
//! Legendary Creature — Human Warrior, 2/3
//!
//! {R}, {T}, Discard a card: Create a token that's a copy of another target creature you control.
//! It gains haste and "When this token dies, draw a card." Sacrifice it at the beginning of the
//! next end step. Activate only as a sorcery.
//! Blitz {1}{R} (If you cast this spell for its blitz cost, it gains haste and "When this creature
//! dies, draw a card." Sacrifice it at the beginning of the next end step.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JaxisTheTroublemaker
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{R}"),
            &[CostPart::TAP, CostPart::discard(Filter::Any)],
        ))
        .as_a_sorcery()
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )
            .other(),
        )
        .effect(&sequence(&[
            create_copy(you(), target()),
            modify(
                those(),
                &[
                    Modification::AddKeywords(Keywords::HASTE),
                    Modification::grant(0),
                ],
                Duration::Indefinite,
            ),
            delay_with(1, those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
        Ability::blitz(),
        Ability::BLITZ_DRAW,
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .casting(&[CastingOption::Blitz {
        cost: mana("{1}{R}"),
        parts: &[],
    }])
    .grants(&[Ability::triggered(&Trigger::DIES).effect(&draw(you(), 1))])
    .card();
