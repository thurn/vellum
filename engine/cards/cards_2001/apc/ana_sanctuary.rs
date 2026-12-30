// Generated from the card store by `just card header`: notes go below the end marker.
//! Ana Sanctuary {2}{G}
//! Enchantment
//!
//! At the beginning of your upkeep, if you control a blue or black permanent, target creature gets
//! +1/+1 until end of turn. If you control a blue permanent and a black permanent, that creature
//! gets +5/+5 until end of turn instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnaSanctuary
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::AnyOf(&[
                            Filter::Colors(Colors::BLUE),
                            Filter::Colors(Colors::BLACK),
                        ]),
                        Filter::Whose(&Players::You),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .target(&TargetSpec::creature())
            .effect(&if_else(
                Condition::All(&[
                    Condition::Compare(
                        Amount::Count(&permanents(Filter::All(&[
                            Filter::Types(Types::PERMANENT),
                            Filter::Whose(&Players::You),
                            Filter::InZone(Zone::Battlefield),
                            Filter::Colors(Colors::BLUE),
                        ]))),
                        Comparison::AtLeast,
                        Amount::Fixed(1),
                    ),
                    Condition::Compare(
                        Amount::Count(&permanents(Filter::All(&[
                            Filter::Types(Types::PERMANENT),
                            Filter::Whose(&Players::You),
                            Filter::InZone(Zone::Battlefield),
                            Filter::Colors(Colors::BLACK),
                        ]))),
                        Comparison::AtLeast,
                        Amount::Fixed(1),
                    ),
                ]),
                &modify(
                    target(),
                    &[Modification::ModifyPt(5, 5)],
                    Duration::EndOfTurn,
                ),
                &modify(
                    target(),
                    &[Modification::ModifyPt(1, 1)],
                    Duration::EndOfTurn,
                ),
            )),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();
