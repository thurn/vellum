// Generated from the card store by `just card header`: notes go below the end marker.
//! Sheltered Valley
//! Land
//!
//! If this land would enter, instead sacrifice each other permanent named Sheltered Valley you
//! control, then put this land onto the battlefield.
//! At the beginning of your upkeep, if you control three or fewer lands, you gain 1 life.
//! {T}: Add {C}.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShelteredValley
    .abilities(&[
        Ability::replacing(&Replacement::this_enters(Rewrite::SacrificeAllFirst(
            &Filter::Named(Card::ShelteredValley),
        ))),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtMost,
                Amount::Fixed(3),
            ))
            .effect(&gain_life(you(), 1)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const VALLEY: &str = Card::ShelteredValley;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Sheltered Valley: a second one sacrifices the first as it is played")
                .battlefield(P0, &[VALLEY])
                .hand(P0, &[VALLEY])
                .actions(&[
                    ME.plays(VALLEY),
                    ME.has(Zone::Battlefield, VALLEY, 1),
                    ME.has(Zone::Graveyard, VALLEY, 1),
                ]),
        ];
}
