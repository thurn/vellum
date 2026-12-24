// Generated from the card store by `just card header`: notes go below the end marker.
//! Conversion Chamber {3}
//! Artifact
//!
//! {2}, {T}: Exile target artifact card from a graveyard. Put a charge counter on this artifact.
//! {2}, {T}, Remove a charge counter from this artifact: Create a 3/3 colorless Phyrexian Golem
//! artifact creature token.
// End of the generated card header.
// Provisional (unread 2ccd5cbb5319, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Conversion Chamber
static PHYREXIAN_GOLEM: CardDef = Token::PhyrexianGolemToken.card();

pub static CARD: CardDef = Printed::ConversionChamber
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&sequence(&[
                exile(target()),
                add_counters(this(), CounterKind::Charge, 1),
            ])),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::TAP, CostPart::remove(CounterKind::Charge)],
        ))
        .effect(&create_tokens(you(), &PHYREXIAN_GOLEM, 1)),
    ])
    .card()
    .creating(&[&PHYREXIAN_GOLEM]);
