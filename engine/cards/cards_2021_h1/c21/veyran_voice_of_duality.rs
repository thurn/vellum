// Generated from the card store by `just card header`: notes go below the end marker.
//! Veyran, Voice of Duality {1}{U}{R}
//! Legendary Creature — Efreet Wizard, 2/2
//!
//! Magecraft — Whenever you cast or copy an instant or sorcery spell, Veyran gets +1/+1 until end
//! of turn.
//! If you casting or copying an instant or sorcery spell causes a triggered ability of a permanent
//! you control to trigger, that ability triggers an additional time.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VeyranVoiceOfDuality
    .abilities(&[
        Ability::triggered(&const { Trigger::casts_or_copies(Players::You, instant_or_sorcery()) })
            .effect(&modify(
                this(),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            ))
            .magecraft(),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::TriggersAgain {
                sources: TriggerSources::Permanents(Filter::Whose(&Players::You)),
                cause: TriggerCause::CastOrCopySpell(&const { instant_or_sorcery() }),
                spells: false,
                another: false,
            },
            when: When::AsUsual,
        }),
    ])
    .card();
