// Generated from the card store by `just card header`: notes go below the end marker.
//! Visions of Dread {2}{B}
//! Sorcery
//!
//! Target opponent puts a creature card of their choice from their graveyard onto the battlefield
//! under your control.
//! Flashback {8}{B}{B}. This spell costs {X} less to cast this way, where X is the greatest mana
//! value of a commander you own on the battlefield or in the command zone. (You may cast this card
//! from your graveyard for its flashback cost. Then exile it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
/// "X, where X is the greatest mana value of a commander you own on the battlefield or in the command
/// zone".
const COMMANDER_MV: Amount = Amount::Greatest(Stat::ManaValue, &COMMANDERS_IN_PLAY_OR_COMMAND_ZONE);

pub static CARD: CardDef = Printed::VisionsOfDread
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                choose(
                    target_player(),
                    cards_in(Zone::Graveyard, &target_player(), creature()),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                Effect::OwnersPut(&put_onto_battlefield(&onto_battlefield_under(
                    those(),
                    you(),
                ))),
            ])),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessByForKind(CastingKind::Flashback, &COMMANDER_MV),
        ))
        .on_the_stack(),
    ])
    .casting(&[CastingOption::Flashback {
        cost: mana("{8}{B}{B}"),
        parts: &[],
    }])
    .card();
