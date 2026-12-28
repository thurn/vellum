// Generated from the card store by `just card header`: notes go below the end marker.
//! Bilbo's Gambit {1}{W}
//! Instant
//!
//! Gift a Treasure (You may promise an opponent a gift as you cast this spell. If you do, they
//! create a Treasure token before its other effects. It's an artifact with "{T}, Sacrifice this
//! token: Add one mana of any color.")
//! Return target spell to its owner's hand. If the gift was promised, players can't cast spells
//! this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{GIFT_A_TREASURE, TREASURE};

static NO_SPELLS: RuleChange = RuleChange {
    players: Players::EachPlayer,
    what: Governed::CastSpells(Filter::Any),
    when: When::Never,
};

pub static CARD: CardDef = Printed::BilbosGambit
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            Effect::gift_promised(&GIFT_A_TREASURE),
            return_to_hand(target()),
            if_then(
                Condition::Paid(CastingKind::Gift),
                &change_rule(&NO_SPELLS, Duration::EndOfTurn),
            ),
        ]))])
    .casting(&[CastingOption::Gift])
    .card()
    .creating(&[&TREASURE]);
