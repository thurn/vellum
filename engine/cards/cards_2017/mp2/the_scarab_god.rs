// Generated from the card store by `just card header`: notes go below the end marker.
//! The Scarab God {3}{U}{B}
//! Legendary Creature — God, 5/5
//!
//! At the beginning of your upkeep, each opponent loses X life and you scry X, where X is the
//! number of Zombies you control.
//! {2}{U}{B}: Exile target creature card from a graveyard. Create a token that's a copy of it,
//! except it's a 4/4 black Zombie.
//! When The Scarab God dies, return it to its owner's hand at the beginning of the next end step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheScarabGod
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .where_x()
            .effect(&sequence(&[
                Effect::LoseLife {
                    player: each_opponent(),
                    amount: Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Zombie),
                        Filter::Whose(&Players::You),
                    ]))),
                },
                Effect::Scry {
                    player: you(),
                    count: Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Zombie),
                        Filter::Whose(&Players::You),
                    ]))),
                },
            ])),
        Ability::activated(Cost::mana(mana("{2}{U}{B}")))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&sequence(&[
                exile(target()),
                create_copy_except(you(), those(), ExceptIx::new(0)),
            ])),
        Ability::triggered(&Trigger::DIES)
            .effect(&delay_with(3, Objects::TriggeredOnIn(Zone::Graveyard))),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_hand(carried_object())),
    ])
    .wordings(&[
        Wording::of(0).says_you().joined(&[Join::And]),
        Wording::of(1).refers(&[(0, Reference::It)]),
        Wording::of(2).refers(&[(1, Reference::It), (2, Reference::It)]),
    ])
    .excepts(&[CopyException(&[
        CopyChange::PowerToughness(4, 4),
        CopyChange::Colors(vellum_card::ColorWords::new(Colors::BLACK)),
        CopyChange::CreatureType(Subtype::Zombie),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
