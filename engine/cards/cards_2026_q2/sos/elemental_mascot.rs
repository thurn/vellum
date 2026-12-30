// Generated from the card store by `just card header`: notes go below the end marker.
//! Elemental Mascot {1}{U}{R}
//! Creature — Elemental Bird, 1/4
//!
//! Flying, vigilance
//! Opus — Whenever you cast an instant or sorcery spell, this creature gets +1/+0 until end of
//! turn. If five or more mana was spent to cast that spell, exile the top card of your library. You
//! may play that card until the end of your next turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElementalMascot
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(&sequence(
            &[
                modify(this(), &[Modification::ModifyPt(1, 0)], Duration::EndOfTurn),
                if_then(
                    Condition::Compare(
                        Amount::Paid(PaidAmount::ManaSpent(Objects::TriggeredOn)),
                        Comparison::AtLeast,
                        Amount::Fixed(5),
                    ),
                    &sequence(&[
                        exile(top_of_library(&you(), 1)),
                        permit_cast(
                            you(),
                            those(),
                            Duration::EndOfYourNextTurn,
                            CastTerms::PLAIN.played(),
                        ),
                    ]),
                ),
            ],
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::That(ReferenceNoun::Spell)),
        (2, Reference::That(ReferenceNoun::Card)),
    ])])
    .flavor_words(&[FlavorWord::new(0, "Opus")])
    .card();
