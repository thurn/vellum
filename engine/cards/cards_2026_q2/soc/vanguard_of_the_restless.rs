// Generated from the card store by `just card header`: notes go below the end marker.
//! Vanguard of the Restless {2}{W}
//! Creature — Spirit Knight, 2/2
//!
//! Flying
//! Spirits you control get +1/+1 for each time you've cast your commander from the command zone
//! this game.
//! Whenever a Spirit you control enters, you may pay {2}{W}. If you do, return this card from your
//! graveyard to the battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const COMMANDER_CASTS: Amount = Amount::CommanderCasts(Players::You);

const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Spirit),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::VanguardOfTheRestless
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Subtype(Subtype::Spirit),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::plus_pt_by(&COMMANDER_CASTS, &COMMANDER_CASTS)],
        }),
        Ability::triggered(&TRIGGER_0)
            .in_graveyard()
            .effect(&sequence(&[
                may_pay(you(), mana("{2}{W}")),
                if_then(if_you_do(), &return_to_battlefield(this())),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
