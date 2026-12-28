// Generated from the card store by `just card header`: notes go below the end marker.
//! Single Combat {3}{W}{W}
//! Sorcery
//!
//! Each player chooses a creature or planeswalker they control, then sacrifices the rest. Players
//! can't cast creature or planeswalker spells until the end of your next turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURE_OR_PLANESWALKER: Types = Types::CREATURE.union(Types::PLANESWALKER);

pub static CARD: CardDef = Printed::SingleCombat
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Keep(KeepEffect::ByType {
            players: Players::EachPlayer,
            among: Filter::Types(CREATURE_OR_PLANESWALKER),
            types: &[CREATURE_OR_PLANESWALKER],
            chosen_by_you: false,
        }),
        change_rule(
            &RuleChange {
                players: Players::EachPlayer,
                what: Governed::CastSpells(Filter::Types(CREATURE_OR_PLANESWALKER)),
                when: When::Never,
            },
            Duration::EndOfYourNextTurn,
        ),
    ]))])
    .card();
