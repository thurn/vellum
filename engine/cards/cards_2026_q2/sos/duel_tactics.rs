// Generated from the card store by `just card header`: notes go below the end marker.
//! Duel Tactics {R}
//! Sorcery
//!
//! Duel Tactics deals 1 damage to target creature. It can't block this turn.
//! Flashback {1}{R} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (unread 976c012cd364, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DuelTactics
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(1),
            },
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .casting(&[CastingOption::Flashback {
        cost: mana("{1}{R}"),
        parts: &[],
    }])
    .card();
