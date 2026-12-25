// Generated from the card store by `just card header`: notes go below the end marker.
//! Staff of Eden, Vault's Key {6}
//! Legendary Artifact
//!
//! When Staff of Eden enters, put target legendary permanent card not named Staff of Eden, Vault's
//! Key from a graveyard onto the battlefield under your control.
//! {T}: Draw a card for each permanent you control but don't own.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Legendary permanent card not named Staff of Eden, Vault's Key".
const OTHER_LEGENDARY_PERMANENT: Filter = Filter::All(&[
    Filter::Types(Types::PERMANENT),
    Filter::Supertypes(Supertypes::LEGENDARY),
    Filter::Not(&Filter::Named("Staff of Eden, Vault's Key")),
]);

/// "Each permanent you control but don't own".
const CONTROLLED_NOT_OWNED: Objects = permanents(Filter::All(&[
    Filter::Whose(&Players::You),
    Filter::Not(&Filter::Owned(&Players::You)),
]));

pub static CARD: CardDef = Printed::StaffOfEdenVaultsKey
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                OTHER_LEGENDARY_PERMANENT,
            ))
            .effect(&put_onto_battlefield(&onto_battlefield_under(
                target(),
                Players::You,
            ))),
        Ability::activated(Cost::TAP).effect(&Effect::Draw {
            player: you(),
            count: Amount::Count(&CONTROLLED_NOT_OWNED),
        }),
    ])
    .card();
