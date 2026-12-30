// Generated from the card store by `just card header`: notes go below the end marker.
//! Spellbinding Soprano {1}{R}
//! Creature — Human Bard, 2/2
//!
//! Whenever this creature attacks, instant and sorcery spells you cast this turn cost {1} less to
//! cast.
//! Encore {3}{R} ({3}{R}, Exile this card from your graveyard: For each opponent, create a token
//! copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the
//! beginning of the next end step. Activate only as a sorcery.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpellbindingSoprano
    .abilities(&[
        whenever_attacks(&change_rule(
            &RuleChange::spell_costs(Players::You, instant_or_sorcery(), SpellCost::Less(1)),
            Duration::EndOfTurn,
        )),
        Ability::encore(
            mana("{3}{R}"),
            &for_each_player(each_opponent(), &sequence(&Ability::encore_steps(2))),
        ),
        Ability::encore_sacrifice(),
    ])
    .card();
