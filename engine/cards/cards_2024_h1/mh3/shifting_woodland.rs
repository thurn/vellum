// Generated from the card store by `just card header`: notes go below the end marker.
//! Shifting Woodland
//! Land
//!
//! This land enters tapped unless you control a Forest.
//! {T}: Add {G}.
//! Delirium — {2}{G}{G}: This land becomes a copy of target permanent card in your graveyard until
//! end of turn. Activate only if there are four or more card types among cards in your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShiftingWoodland
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            1,
            &Filter::Subtype(Subtype::Forest),
        )),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::activated(Cost::mana(mana("{2}{G}{G}")))
            .only_if(&Condition::Compare(
                Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(4),
            ))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&become_copy(this(), target(), Duration::EndOfTurn)),
    ])
    .flavor_words(&[FlavorWord::new(2, "Delirium")])
    .card();
