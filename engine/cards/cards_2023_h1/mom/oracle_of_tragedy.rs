// Generated from the card store by `just card header`: notes go below the end marker.
//! Oracle of Tragedy {1}{U}
//! Creature — Human Wizard, 1/3
//!
//! When this creature enters or dies, choose one —
//! • Draw a card, then discard a card.
//! • Shuffle up to four target cards with mana value 3 or greater from your graveyard into your
//! library.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MODAL: Modal = Modal::choose_one(&[
    Mode::new(&sequence(&[draw(you(), 1), discard(you(), 1)]), &[]),
    Mode::new(
        &shuffle_into(you(), target()),
        &[TargetSpec::up_to(
            4,
            TargetKind::GraveyardCard,
            Filter::All(&[mana_value_at_least(3), yours()]),
        )],
    ),
]);

pub static CARD: CardDef = Printed::OracleOfTragedy
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&MODAL),
        Ability::triggered(&Trigger::DIES)
            .choosing(&MODAL)
            .in_paragraph_before(),
    ])
    .card();
