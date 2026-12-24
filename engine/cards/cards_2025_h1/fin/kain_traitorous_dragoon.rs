// Generated from the card store by `just card header`: notes go below the end marker.
//! Kain, Traitorous Dragoon {2}{B}
//! Legendary Creature — Human Knight, 2/4
//!
//! Jump — During your turn, Kain has flying.
//! Whenever Kain deals combat damage to a player, that player gains control of Kain. If they do,
//! you draw that many cards, create that many tapped Treasure tokens, then lose that much life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

/// "You draw that many cards, create that many tapped Treasure tokens, then lose that much life."
static SPOILS: Effect = sequence(&[
    Effect::Draw {
        player: you(),
        count: Amount::Carried,
    },
    create_tokens_arriving(you(), &TREASURE, Amount::Carried, Arrival::TAPPED),
    Effect::LoseLife {
        player: you(),
        amount: Amount::Carried,
    },
]);

pub static CARD: CardDef = Printed::KainTraitorousDragoon
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            modify(
                this(),
                &[Modification::ControlBy(&that_player())],
                Duration::Indefinite,
            ),
            if_then(Condition::Did, &SPOILS),
        ])),
    ])
    .flavor_words(&[FlavorWord::new(0, "Jump")])
    .card()
    .creating(&[&TREASURE]);
