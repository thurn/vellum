// Generated from the card store by `just card header`: notes go below the end marker.
//! Redemption Choir {2}{W}{W}
//! Creature — Vampire Cleric, 3/3
//!
//! Lifelink
//! Coven — Whenever this creature enters or attacks, if you control three or more creatures with
//! different powers, return target permanent card with mana value 3 or less from your graveyard to
//! the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ENTERS_OR_ATTACKS: Trigger = Trigger::ENTERS.also(&Trigger::ATTACKS);

/// "If you control three or more creatures with different powers."
const THREE_POWERS: Condition = Condition::Compare(
    Amount::Distinct(
        Quality::Power,
        &permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
    ),
    Comparison::AtLeast,
    Amount::Fixed(3),
);

static RETURN: PutOnto = PutOnto {
    objects: target(),
    under: None,
    tapped: false,
    linked: false,
    attacking: None,
    counters: &[],
    changed: &[],
    attacking_if: None,
    counters_if: None,
};

pub static CARD: CardDef = Printed::RedemptionChoir
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::triggered(&ENTERS_OR_ATTACKS)
        .only_if(&THREE_POWERS)
        .coven()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::Whose(&Players::You),
                mana_value_at_most(3),
            ]),
        ))
        .effect(&put_onto_battlefield(&RETURN))])
    .card();
