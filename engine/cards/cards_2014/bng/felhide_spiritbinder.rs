// Generated from the card store by `just card header`: notes go below the end marker.
//! Felhide Spiritbinder {3}{R}
//! Creature — Minotaur Shaman, 3/4
//!
//! Inspired — Whenever this creature becomes untapped, you may pay {1}{R}. If you do, create a
//! token that's a copy of another target creature, except it's an enchantment in addition to its
//! other types. It gains haste. Exile it at the beginning of the next end step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FelhideSpiritbinder
    .excepts(&[CopyException(&[CopyChange::AddCardTypes(
        Types::ENCHANTMENT,
    )])])
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_UNTAPPED)
            .inspired()
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other())
            .effect(&sequence(&[
                may_pay(you(), mana("{1}{R}")),
                if_then(
                    if_you_do(),
                    &sequence(&[
                        create_copy_except(you(), target(), ExceptIx::new(0)),
                        modify(
                            those(),
                            &[Modification::AddKeywords(Keywords::HASTE)],
                            Duration::Indefinite,
                        ),
                        delay_with(1, those()),
                    ]),
                ),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&exile(Objects::Carried)),
    ])
    .card();
