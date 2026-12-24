// Generated from the card store by `just card header`: notes go below the end marker.
//! Rootwise Survivor {3}{G}{G}
//! Creature — Human Survivor, 3/4
//!
//! Haste
//! Survival — At the beginning of your second main phase, if this creature is tapped, put three
//! +1/+1 counters on up to one target land you control. That land becomes a 0/0 Elemental creature
//! in addition to its other types. It gains haste until your next turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RootwiseSurvivor
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::first_step(TurnStep::PostcombatMain, Players::You))
            .only_if(&Condition::Is(this(), Filter::Tapped))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[land(), yours()]),
            ))
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 3),
                modify(
                    target(),
                    &[
                        Modification::AddTypes(Types::CREATURE),
                        Modification::AddSubtype(Subtype::Elemental),
                        Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(0)),
                    ],
                    Duration::Indefinite,
                ),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::UntilYourNextTurn,
                ),
            ])),
    ])
    .flavor_words(&[FlavorWord::new(0, "Survival")])
    .card();
