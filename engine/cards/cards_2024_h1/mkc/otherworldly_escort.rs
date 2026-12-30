// Generated from the card store by `just card header`: notes go below the end marker.
//! Otherworldly Escort {3}{W}
//! Creature — Human Detective, 4/3
//!
//! Flash
//! When this creature dies, if it's not a Spirit, return it to the battlefield under its owner's
//! control with four charge counters on it. It's a Spirit Detective. (It's no longer a Human.)
//! {1}{W}, {T}, Remove a charge counter from this creature: Destroy target creature that dealt
//! damage to you this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Return it ... under its owner's control with four charge counters on it. It's a Spirit
/// Detective."
static RETURN: PutOnto = PutOnto {
    objects: Objects::TriggeredOnIn(Zone::Graveyard),
    under: None,
    tapped: false,
    linked: false,
    attacking: None,
    counters: &[(CounterKind::Charge, Amount::Fixed(4))],
    changed: &[
        Modification::SetSubtype(Subtype::Spirit),
        Modification::AddSubtype(Subtype::Detective),
    ],
    attacking_if: None,
    counters_if: None,
};

/// "If it's not a Spirit", as it last existed on the battlefield.
static NOT_SPIRIT: Condition = Condition::Not(&Condition::Is(
    Objects::TriggeredOn,
    Filter::Subtype(Subtype::Spirit),
));

pub static CARD: CardDef = Printed::OtherworldlyEscort
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::DIES)
            .only_if(&NOT_SPIRIT)
            .effect(&put_onto_battlefield(&RETURN)),
        Ability::activated(Cost::of(
            mana("{1}{W}"),
            &[CostPart::TAP, CostPart::remove(CounterKind::Charge)],
        ))
        .targeting(&[TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::DealtDamageToYouThisTurn,
        ]))])
        .effect(&destroy(target())),
    ])
    .card();
