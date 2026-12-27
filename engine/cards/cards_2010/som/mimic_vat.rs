// Generated from the card store by `just card header`: notes go below the end marker.
//! Mimic Vat {3}
//! Artifact
//!
//! Imprint — Whenever a nontoken creature dies, you may exile that card. If you do, return each
//! other card exiled with this artifact to its owner's graveyard.
//! {3}, {T}: Create a token that's a copy of a card exiled with this artifact. It gains haste.
//! Exile it at the beginning of the next end step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};
const NONTOKEN_DIES: Trigger = Trigger::of(
    TriggerEvent::Dies,
    Subject::A(Filter::All(&[creature(), Filter::Not(&Filter::Token)])),
);
pub static CARD: CardDef = Printed::MimicVat
    .abilities(&[
        Ability::triggered(&NONTOKEN_DIES)
            .effect(&sequence(&[
                may(you(), &exile_linked(that_card_where_it_went())),
                if_then(
                    if_you_do(),
                    &put_into_graveyard(Objects::ExceptThose(&Objects::ExiledWithThis)),
                ),
            ]))
            .imprint(),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP])).effect(&sequence(&[
            create_copy(you(), exiled_with_this()),
            modify(
                those(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::Indefinite,
            ),
            delay_with(2, those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&exile(Objects::Carried)),
    ])
    .card();
