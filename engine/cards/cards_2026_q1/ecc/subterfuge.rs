// Generated from the card store by `just card header`: notes go below the end marker.
//! Subterfuge {4}{U}
//! Creature — Elemental Incarnation, 3/5
//!
//! When this creature enters, target creature gains flying and "Whenever this creature deals combat
//! damage to a player, draw that many cards" until end of turn.
//! Encore {7}{U}{U} ({7}{U}{U}, Exile this card from your graveyard: For each opponent, create a
//! token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the
//! beginning of the next end step. Activate only as a sorcery.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Subterfuge
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[
                    Modification::AddKeywords(Keywords::FLYING),
                    Modification::grant(0),
                ],
                Duration::EndOfTurn,
            )),
        Ability::encore(
            mana("{7}{U}{U}"),
            &for_each_player(each_opponent(), &sequence(&Ability::encore_steps(2))),
        ),
        Ability::encore_sacrifice(),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&Effect::Draw {
            player: you(),
            count: Amount::Carried,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
