// Generated from the card store by `just card header`: notes go below the end marker.
//! Mister Gutsy {2}
//! Artifact Creature — Robot Soldier, 1/1
//!
//! Whenever you cast an Aura or Equipment spell, put a +1/+1 counter on this creature.
//! When this creature dies, create X Junk tokens, where X is the number of +1/+1 counters on it.
//! (They're artifacts with "{T}, Sacrifice this token: Exile the top card of your library. You may
//! play that card this turn. Activate only as a sorcery.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::JUNK;

pub static CARD: CardDef = Printed::MisterGutsy
    .abilities(&[
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Aura),
                Filter::Subtype(Subtype::Equipment),
            ]),
        ))
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::triggered(&Trigger::DIES)
            .where_x()
            .effect(&create_tokens_arriving(
                you(),
                &JUNK,
                Amount::Counters(Objects::This, CounterKind::PlusOne),
                Arrival::NONE,
            )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&JUNK]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GUTSY: &str = Card::MisterGutsy;

    /// With no +1/+1 counter, X is 0.
    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Mister Gutsy that dies with no counters creates no Junk")
                .interaction(&[Card::Murder])
                .battlefield(P0, &[GUTSY, Card::Swamp, Card::Swamp, Card::Swamp])
                .hand(P0, &[Card::Murder])
                .actions(&[
                    ME.casts(Card::Murder),
                    Resolve,
                    Resolve,
                    ME.controls("Junk Token", 0),
                ]),
        ];
}
