// Generated from the card store by `just card header`: notes go below the end marker.
//! The Phasing of Zhalfir {2}{U}{U}
//! Enchantment — Saga
//!
//! Read ahead (Choose a chapter and start with that many lore counters. Add one after your draw
//! step. Skipped chapters don't trigger. Sacrifice after III.)
//! I, II — Another target nonland permanent phases out. It can't phase in for as long as you
//! control this Saga.
//! III — Destroy all creatures. For each creature destroyed this way, its controller creates a 2/2
//! black Phyrexian creature token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: The Phasing of Zhalfir
static PHYREXIAN: CardDef = Token::PhyrexianToken.card();

const PHASE: Effect = sequence(&[
    phase_out(target()),
    Effect::ChangeRule {
        rule: &RuleChange {
            players: Players::You,
            what: Governed::CantPhaseIn(target()),
            when: When::Never,
        },
        duration: Duration::WhileSource(SourceBound::YOU_CONTROL),
    },
]);

pub static CARD: CardDef = Printed::ThePhasingOfZhalfir
    .keywords(Keywords::READ_AHEAD)
    .abilities(&[
        Ability::chapters::<1, 2>()
            .target(&TargetSpec::permanent(Filter::Not(&land())).other())
            .effect(&PHASE),
        Ability::chapter(3).effect(&sequence(&[
            destroy(permanents(creature())),
            for_each_player(
                each_player(),
                &create_tokens_arriving(
                    that_player(),
                    &PHYREXIAN,
                    Amount::ThoseOf(that_player()),
                    Arrival::NONE,
                ),
            ),
        ])),
    ])
    .card()
    .creating(&[&PHYREXIAN]);
