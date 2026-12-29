// Generated from the card store by `just card header`: notes go below the end marker.
//! Joven and Chandler {2}{R}{R}{R}
//! Legendary Creature — Human Rogue, 3/3
//!
//! Whenever an artifact is put into a graveyard from the battlefield, put a number of +1/+1
//! counters equal to that artifact's mana value on Joven and Chandler.
//! {R}{R}{R}, {T}: Gain control of target artifact until end of turn. Untap it. It gains haste
//! until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ARTIFACT_DIES: Trigger = Trigger::put_into_graveyard_from(
    ZoneSet::BATTLEFIELD,
    vellum_card::Subject::A(Filter::Types(Types::ARTIFACT)),
);

pub static CARD: CardDef = Printed::JovenAndChandler
    .abilities(&[
        Ability::triggered(&ARTIFACT_DIES).effect(&Effect::AddCounters {
            objects: this(),
            kind: CounterKind::PlusOne,
            count: Amount::ManaValue(Objects::TriggeredOn),
        }),
        Ability::activated(Cost::of(mana("{R}{R}{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&sequence(&[
                modify(target(), &[Modification::Control], Duration::EndOfTurn),
                Effect::Untap(target()),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
