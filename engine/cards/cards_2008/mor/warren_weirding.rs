// Generated from the card store by `just card header`: notes go below the end marker.
//! Warren Weirding {1}{B}
//! Kindred Sorcery — Goblin
//!
//! Target player sacrifices a creature of their choice. If a Goblin is sacrificed this way, that
//! player creates two 1/1 black Goblin Rogue creature tokens, and those tokens gain haste until end
//! of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static GOBLIN_ROGUE: CardDef = Token::GoblinRogueToken.card();
pub static CARD: CardDef = Printed::WarrenWeirding
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            sacrifice_chosen(target_player(), creature(), 1),
            if_then(
                Condition::Is(sacrificed(), Filter::Subtype(Subtype::Goblin)),
                &sequence(&[
                    create_tokens(target_player(), &GOBLIN_ROGUE, 2),
                    modify(
                        those(),
                        &[Modification::AddKeywords(Keywords::HASTE)],
                        Duration::EndOfTurn,
                    ),
                ]),
            ),
        ]))])
    .card()
    .creating(&[&GOBLIN_ROGUE]);
