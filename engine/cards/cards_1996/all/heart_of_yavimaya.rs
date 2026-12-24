// Generated from the card store by `just card header`: notes go below the end marker.
//! Heart of Yavimaya
//! Land
//!
//! If this land would enter, sacrifice a Forest instead. If you do, put this land onto the
//! battlefield. If you don't, put it into its owner's graveyard.
//! {T}: Add {G}.
//! {T}: Target creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 640592b18264, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeartOfYavimaya
    .abilities(&[
        Ability::replacing(&Replacement::enters_unless(&CostPart::sacrifice(
            Filter::Subtype(Subtype::Forest),
        ))),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
