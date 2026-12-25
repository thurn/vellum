// Generated from the card store by `just card header`: notes go below the end marker.
//! Undercity Upheaval {1}{G}{G}
//! Sorcery
//!
//! Undergrowth — Distribute X +1/+1 counters among any number of target creatures you control,
//! where X is the number of creature cards in your graveyard as you cast this spell. Creatures you
//! control gain vigilance until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::{DividedTotal, SpecIx};

const CREATURE_CARDS: Amount = Amount::Count(&Objects::Matching(&graveyard_of(&you()), creature()));

pub static CARD: CardDef = Printed::UndercityUpheaval
    .abilities(&[Ability::spell()
        .undergrowth()
        .target(&TargetSpec::permanent(creature_you_control()).range(0, u8::MAX))
        .effect(&sequence(&[
            Effect::AddCounters {
                objects: target(),
                kind: CounterKind::PlusOne,
                count: Amount::Divided {
                    spec: SpecIx::new(0),
                    total: DividedTotal::Of(&CREATURE_CARDS),
                },
            },
            modify(
                permanents(creature_you_control()),
                &[Modification::AddKeywords(Keywords::VIGILANCE)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
