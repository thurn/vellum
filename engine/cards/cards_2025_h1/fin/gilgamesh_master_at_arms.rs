// Generated from the card store by `just card header`: notes go below the end marker.
//! Gilgamesh, Master-at-Arms {4}{R}{R}
//! Legendary Creature — Human Samurai, 6/6
//!
//! Whenever Gilgamesh enters or attacks, look at the top six cards of your library. You may put any
//! number of Equipment cards from among them onto the battlefield. Put the rest on the bottom of
//! your library in a random order. When you put one or more Equipment onto the battlefield this
//! way, you may attach one of them to a Samurai you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EQUIPMENT: Choose = Choose {
    count: u8::MAX,
    up_to: true,
    filter: Filter::Subtype(Subtype::Equipment),
    to: PutTo::Battlefield { tapped: false },
    different: None,
};

const LOOK: Effect = sequence(&[
    dig_choose(
        you(),
        6,
        &EQUIPMENT,
        LibraryRest::Bottom(LibraryOrder::Random),
    ),
    reflexive_carrying_objects(
        Condition::Compare(
            Amount::Count(&Objects::Those),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ),
        2,
        &Objects::Those,
    ),
]);

const YOURS: Objects = Objects::All {
    zone: Zone::Battlefield,
    filter: yours(),
};

pub static CARD: CardDef = Printed::GilgameshMasterAtArms
    .abilities(&[
        when_enters(&LOOK),
        whenever_attacks(&LOOK).in_paragraph_before(),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&sequence(&[
            may_choose(
                you(),
                Objects::Matching(&Objects::Carried, Filter::Subtype(Subtype::Equipment)),
                Prompt::new(Purpose::AttachWhich).most(1),
            ),
            for_each_object(
                those(),
                &sequence(&[
                    choose(
                        you(),
                        Objects::Matching(&YOURS, Filter::Subtype(Subtype::Samurai)),
                        Prompt::new(Purpose::AttachTo).most(1),
                    ),
                    attach(Objects::Each, those()),
                ]),
            ),
        ])),
    ])
    .card();
