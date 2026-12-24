// Generated from the card store by `just card header`: notes go below the end marker.
//! Molly Hayes, Runaway {2}{R}
//! Legendary Creature — Mutant Hero, 3/3
//!
//! Power-up — {5}{R}: Put two +1/+1 counters on Molly Hayes. Exile the top card of your library.
//! Until the end of your next turn, you may play that card. (Activate each power-up ability only
//! once. Reduce the cost by her mana cost if she entered this turn.)
// End of the generated card header.
// Provisional (unread 3dcfc83a91f5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MollyHayesRunaway
    .abilities(&[Ability::activated(Cost::mana(mana("{5}{R}")))
        .power_up()
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 2),
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfYourNextTurn,
                CastTerms::PLAIN.played(),
            ),
        ]))])
    .card();
