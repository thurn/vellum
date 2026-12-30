// Generated from the card store by `just card header`: notes go below the end marker.
//! Sefris of the Hidden Ways {W}{U}{B}
//! Legendary Creature — Human Wizard, 2/3
//!
//! Whenever one or more creature cards are put into your graveyard from anywhere, venture into the
//! dungeon. This ability triggers only once each turn. (To venture into the dungeon, enter the
//! first room or advance to the next room.)
//! Create Undead — Whenever you complete a dungeon, return target creature card from your graveyard
//! to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SefrisOfTheHiddenWays
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::PutIntoGraveyard { from: None },
                    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
                )
                .whose(Players::You)
                .batched()
            },
        )
        .triggers_once_each_turn()
        .effect(&venture(you())),
        Ability::triggered(&Trigger::completes_dungeon(Players::You))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&return_to_battlefield(target())),
    ])
    .flavor_words(&[FlavorWord::new(1, "Create Undead")])
    .card()
    .creating(&[
        &crate::tafr::lost_mine_of_phandelver::CARD,
        &crate::tafr::dungeon_of_the_mad_mage::CARD,
        &crate::tafr::tomb_of_annihilation::CARD,
    ]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
