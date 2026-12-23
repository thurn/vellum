// Generated from the card store by `just card header`: notes go below the end marker.
//! Zell Dincht {2}{R}
//! Legendary Creature — Human Monk, 0/3
//!
//! You may play an additional land on each of your turns.
//! Zell Dincht gets +1/+0 for each land you control.
//! At the beginning of your end step, return a land you control to its owner's hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LANDS_YOU_CONTROL: Objects = permanents(Filter::All(&[land(), yours()]));

pub static CARD: CardDef = Printed::ZellDincht
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::ExtraLandPlays(1),
            when: When::AsUsual,
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::plus_pt_by(
                &Amount::Count(&LANDS_YOU_CONTROL),
                &Amount::Fixed(0),
            )],
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            choose(
                you(),
                LANDS_YOU_CONTROL,
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ])),
    ])
    .card();
