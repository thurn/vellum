// Generated from the card store by `just card header`: notes go below the end marker.
//! The Mightstone and Weakstone {5}
//! Legendary Artifact — Powerstone
//!
//! When The Mightstone and Weakstone enters, choose one —
//! • Draw two cards.
//! • Target creature gets -5/-5 until end of turn.
//! {T}: Add {C}{C}. This mana can't be spent to cast nonartifact spells.
//! (Melds with Urza, Lord Protector.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "This mana can't be spent to cast nonartifact spells".
static NOT_NONARTIFACT_SPELLS: ManaRestriction = ManaRestriction {
    cast: Filter::Types(Types::ARTIFACT),
    from: ZoneSet::ALL,
    also: AlsoPays::Everything,
    rider: None,
};

pub static CARD: CardDef = card_with_shape(
    Card::TheMightstoneAndWeakstone,
    PrintedShape::TheMightstoneAndWeakstone,
    &[Printed::TheMightstoneAndWeakstone.abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(&draw(you(), 2), &[]),
            Mode::new(
                &modify(
                    target(),
                    &[Modification::ModifyPt(-5, -5)],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::creature()],
            ),
        ])),
        Ability::tap_for_mana(ManaSet::of(ManaColor::Colorless, 2))
            .spent_only(&NOT_NONARTIFACT_SPELLS),
    ])],
);
