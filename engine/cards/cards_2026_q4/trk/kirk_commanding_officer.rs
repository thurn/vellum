// Generated from the card store by `just card header`: notes go below the end marker.
//! Kirk, Commanding Officer {1}{R}{W}
//! Legendary Creature — Human Officer, 3/3
//!
//! Whenever you attack while creatures you control have total power 8 or greater, exile the top
//! card of your library. You may play that card this turn.
//! {2}, Sacrifice Kirk: Destroy target artifact or enchantment.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KirkCommandingOfficer
    .abilities(&[
        Ability::triggered(&Trigger::attack(Players::You))
            .triggers_while(&Condition::Compare(
                Amount::Power(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(8),
            ))
            .effect(&sequence(&[
                exile(top_of_library(&you(), 1)),
                permit_cast(
                    you(),
                    those(),
                    Duration::EndOfTurn,
                    CastTerms::PLAIN.played().worded_this_turn(),
                ),
            ])),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::ENCHANTMENT),
                ]),
            ))
            .effect(&destroy(target())),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();
