// Generated from the card store by `just card header`: notes go below the end marker.
//! Anthousa, Setessan Hero {3}{G}{G}
//! Legendary Creature — Human Warrior, 4/5
//!
//! Heroic — Whenever you cast a spell that targets Anthousa, up to three target lands you control
//! each become 2/2 Warrior creatures until end of turn. They're still lands.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnthousaSetessanHero
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, targets_this()))
            .heroic()
            .target(&TargetSpec::up_to(
                3,
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[
                        Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(2)),
                        Modification::AddSubtypeWord(vellum_card::SubtypeWord::new(
                            Subtype::Warrior,
                        )),
                        Modification::AddTypes(Types::CREATURE),
                    ],
                    Duration::EndOfTurn,
                ),
                modify(
                    target(),
                    &[Modification::AddTypes(Types::LAND)],
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .card();
