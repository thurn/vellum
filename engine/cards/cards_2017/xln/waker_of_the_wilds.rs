// Generated from the card store by `just card header`: notes go below the end marker.
//! Waker of the Wilds {2}{G}{G}
//! Creature — Merfolk Shaman, 3/3
//!
//! {X}{G}{G}: Put X +1/+1 counters on target land you control. That land becomes a 0/0 Elemental
//! creature with haste. It's still a land.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WakerOfTheWilds
    .abilities(&[Ability::activated(Cost::mana(mana("{X}{G}{G}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            Effect::AddCounters {
                objects: target(),
                kind: CounterKind::PlusOne,
                count: Amount::X,
            },
            modify(
                target(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(0)),
                    Modification::AddKeywords(Keywords::HASTE),
                    Modification::AddTypes(Types::CREATURE),
                    Modification::AddSubtype(Subtype::Elemental),
                ],
                Duration::Indefinite,
            ),
            modify(
                target(),
                &[Modification::AddTypes(Types::LAND)],
                Duration::Indefinite,
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::That(ReferenceNoun::Land)),
        (1, Reference::It),
    ])])
    .card();
