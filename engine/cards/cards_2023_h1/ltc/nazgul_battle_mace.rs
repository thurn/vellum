// Generated from the card store by `just card header`: notes go below the end marker.
//! Nazgûl Battle-Mace {5}
//! Artifact — Equipment
//!
//! Equipped creature has menace, deathtouch, annihilator 1, and "Whenever an opponent sacrifices a
//! nontoken permanent, put that card onto the battlefield under your control unless that player
//! pays 3 life." (Whenever a creature with annihilator 1 attacks, defending player sacrifices a
//! permanent of their choice.)
//! Equip {3}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{PutOnto, Subject};

const TAKEN: PutOnto = PutOnto {
    under: Some(you()),
    ..onto_battlefield(that_card_where_it_went())
};

pub static CARD: CardDef = Printed::NazgulBattleMace
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::AddKeywords(Keywords::MENACE.union(Keywords::DEATHTOUCH)),
                Modification::grant(0),
                Modification::grant(1),
            ],
        }),
        Ability::equip(mana("{3}")),
    ])
    .grants(&[
        Ability::annihilator(1),
        Ability::triggered(
            &const {
                Trigger::sacrifices(
                    Players::EachOpponent,
                    Subject::A(Filter::All(&[
                        Filter::Types(Types::PERMANENT),
                        Filter::Not(&Filter::Token),
                    ])),
                )
            },
        )
        .effect(&unless(
            &put_onto_battlefield(&TAKEN),
            Players::ControllerOf(Objects::TriggeredOn),
            Cost::of_parts(&[CostPart::Life(3)]),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
