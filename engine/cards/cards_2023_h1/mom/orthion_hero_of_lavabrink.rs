// Generated from the card store by `just card header`: notes go below the end marker.
//! Orthion, Hero of Lavabrink {3}{R}
//! Legendary Creature — Human Soldier, 3/3
//!
//! {1}{R}, {T}: Create a token that's a copy of another target creature you control. It gains
//! haste. Sacrifice it at the beginning of the next end step. Activate only as a sorcery.
//! {6}{R}{R}{R}, {T}: Create five tokens that are copies of another target creature you control.
//! They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a
//! sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Another target creature you control".
const ANOTHER_OF_YOURS: TargetSpec = TargetSpec::one(
    TargetKind::Permanent,
    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
)
.other();

pub static CARD: CardDef = Printed::OrthionHeroOfLavabrink
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{R}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .target(&ANOTHER_OF_YOURS)
            .effect(&sequence(&[
                create_copy(you(), target()),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::Indefinite,
                ),
                delay_with(2, those()),
            ])),
        Ability::activated(Cost::of(mana("{6}{R}{R}{R}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .target(&ANOTHER_OF_YOURS)
            .effect(&sequence(&[
                create_copies_arriving(you(), target(), Amount::Fixed(5), None, &Arrival::NONE),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::Indefinite,
                ),
                delay_with(3, those()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
