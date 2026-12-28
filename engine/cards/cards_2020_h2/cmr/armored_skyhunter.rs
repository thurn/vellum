// Generated from the card store by `just card header`: notes go below the end marker.
//! Armored Skyhunter {3}{W}
//! Creature — Cat Knight, 3/3
//!
//! Flying
//! Whenever this creature attacks, look at the top six cards of your library. You may put an Aura
//! or Equipment card from among them onto the battlefield. If an Equipment is put onto the
//! battlefield this way, you may attach it to a creature you control. Put the rest of those cards
//! on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const AURA_OR_EQUIPMENT: Choose = Choose {
    count: 1,
    up_to: true,
    filter: Filter::AnyOf(&[
        Filter::Subtype(Subtype::Aura),
        Filter::Subtype(Subtype::Equipment),
    ]),
    to: PutTo::Battlefield { tapped: false },
    different: None,
};

pub static CARD: CardDef = Printed::ArmoredSkyhunter
    .keywords(Keywords::FLYING)
    .abilities(&[whenever_attacks(&sequence(&[
        dig_choose(
            you(),
            6,
            &AURA_OR_EQUIPMENT,
            LibraryRest::Bottom(LibraryOrder::Random),
        ),
        for_each_object(
            Objects::Matching(&Objects::Those, Filter::Subtype(Subtype::Equipment)),
            &sequence(&[
                may_choose(
                    you(),
                    permanents(creature_you_control()),
                    Prompt::new(Purpose::AttachTo).most(1),
                ),
                attach(Objects::Each, those()),
            ]),
        ),
    ]))])
    .card();
