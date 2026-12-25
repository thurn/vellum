// Generated from the card store by `just card header`: notes go below the end marker.
//! Drogskol Reinforcements {3}{W}
//! Creature — Spirit Soldier, 2/2
//!
//! Melee (Whenever this creature attacks, it gets +1/+1 until end of turn for each opponent you
//! attacked this combat.)
//! Other Spirits you control have melee.
//! Prevent all noncombat damage that would be dealt to Spirits you control.
// End of the generated card header.
// Provisional (unread 744a9ee9a608, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

pub static CARD: CardDef = Printed::DrogskolReinforcements
    .abilities(&[
        Ability::MELEE,
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Spirit),
            ]))),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::replacing(&Replacement {
            replaces: Replaced::Damage(&DamageMatch {
                source: Filter::Any,
                to: Some(Recipients::Permanents(permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Spirit),
                    Filter::Whose(&Players::You),
                ])))),
                combat: Some(false),
            }),
            rewrite: Rewrite::PreventAll,
        }),
    ])
    .grants(&[Ability::MELEE])
    .card();
