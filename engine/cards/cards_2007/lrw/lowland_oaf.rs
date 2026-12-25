// Generated from the card store by `just card header`: notes go below the end marker.
//! Lowland Oaf {3}{R}
//! Creature — Giant Warrior, 3/3
//!
//! {T}: Target Goblin creature you control gets +1/+0 and gains flying until end of turn. Sacrifice
//! that creature at the beginning of the next end step.
// End of the generated card header.
// Provisional (unread 5f860d23b050, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LowlandOaf
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Goblin),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[
                        Modification::ModifyPt(1, 0),
                        Modification::AddKeywords(Keywords::FLYING),
                    ],
                    Duration::EndOfTurn,
                ),
                delay_with(1, target()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();
