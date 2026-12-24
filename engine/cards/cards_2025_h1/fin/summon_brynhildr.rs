// Generated from the card store by `just card header`: notes go below the end marker.
//! Summon: Brynhildr {1}{R}
//! Enchantment Creature — Saga Knight, 2/1
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Chain — Exile the top card of your library. During any turn you put a lore counter on this
//! Saga, you may play that card.
//! II, III — Gestalt Mode — When you next cast a creature spell this turn, it gains haste until end
//! of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "During any turn you put a lore counter on this Saga"
const PUT_LORE: Condition =
    Condition::PutCounterThisTurn(Players::You, Objects::This, CounterKind::Lore);

pub static CARD: CardDef = Printed::SummonBrynhildr
    .abilities(&[
        Ability::chapter(1).effect(&sequence(&[
            exile_linked(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::Indefinite,
                CastTerms::PLAIN.played().only_if(&PUT_LORE),
            ),
        ])),
        Ability::chapters::<2, 3>().effect(&delay(2)),
        Ability::triggered(&Trigger::casts(Players::You, creature()).next_this_turn()).effect(
            &modify(
                Objects::TriggeredOn,
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
        ),
    ])
    .flavor_words(&[
        FlavorWord::new(0, "Chain"),
        FlavorWord::new(1, "Gestalt Mode"),
    ])
    .card();
