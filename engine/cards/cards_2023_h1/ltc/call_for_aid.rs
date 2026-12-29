// Generated from the card store by `just card header`: notes go below the end marker.
//! Call for Aid {4}{R}
//! Sorcery
//!
//! Gain control of all creatures target opponent controls until end of turn. Untap those creatures.
//! They gain haste until end of turn. You can't attack that player this turn. You can't sacrifice
//! those creatures this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CANT_ATTACK_THEM: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::AttackPlayer(target_player()),
    when: When::Never,
};
static CANT_SACRIFICE_THOSE: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::BeSacrificed(Objects::Those),
    when: When::Never,
};

pub static CARD: CardDef = Printed::CallForAid
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            modify(
                permanents_controlled_by(&target_player(), creature()),
                &[Modification::Control],
                Duration::EndOfTurn,
            ),
            Effect::Untap(those()),
            modify(
                those(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
            change_rule(&CANT_ATTACK_THEM, Duration::EndOfTurn),
            change_rule(&CANT_SACRIFICE_THOSE, Duration::EndOfTurn),
        ]))])
    .card();
