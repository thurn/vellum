// Generated from the card store by `just card header`: notes go below the end marker.
//! Sequence Engine {2}{G}
//! Artifact
//!
//! {X}, {T}: Exile target creature card with mana value X from a graveyard. Create a 0/0 green and
//! blue Fractal creature token. Put X +1/+1 counters on it. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 3470b5968a3e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Sequence Engine
static FRACTAL: CardDef = Token::FractalToken.card();

pub static CARD: CardDef = Printed::SequenceEngine
    .abilities(
        &[Ability::activated(Cost::of(mana("{X}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), mana_value_is_x()]),
            ))
            .effect(&sequence(&[
                exile(target()),
                create_tokens(you(), &FRACTAL, 1),
                Effect::AddCounters {
                    objects: those(),
                    kind: CounterKind::PlusOne,
                    count: Amount::X,
                },
            ]))],
    )
    .card()
    .creating(&[&FRACTAL]);
