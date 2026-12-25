// Generated from the card store by `just card header`: notes go below the end marker.
//! Jolrael, Voice of Zhalfir {2}{G}{U}
//! Legendary Creature — Human Druid, 3/3
//!
//! At the beginning of combat on your turn, up to one target land you control becomes an X/X green
//! and blue Bird creature with flying and haste until end of turn, where X is the number of cards
//! in your hand. It's still a land.
//! Whenever a land creature you control deals combat damage to a player, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::JolraelVoiceOfZhalfir
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .where_x()
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[
                        Modification::SetBasePt(
                            &Amount::Count(&hand_of(&Players::You)),
                            &Amount::Count(&hand_of(&Players::You)),
                        ),
                        Modification::SetColors(Colors::GREEN.union(Colors::BLUE)),
                        Modification::AddKeywords(Keywords::FLYING.union(Keywords::HASTE)),
                        Modification::AddTypes(Types::CREATURE),
                        Modification::AddSubtype(Subtype::Bird),
                    ],
                    Duration::EndOfTurn,
                ),
                modify(
                    target(),
                    &[Modification::AddTypes(Types::LAND)],
                    Duration::EndOfTurn,
                ),
            ])),
        Ability::triggered(&Trigger::deals_damage(
            Subject::A(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&draw(you(), 1)),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
