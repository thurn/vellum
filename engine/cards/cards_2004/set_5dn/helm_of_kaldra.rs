// Generated from the card store by `just card header`: notes go below the end marker.
//! Helm of Kaldra {3}
//! Legendary Artifact — Equipment
//!
//! Equipped creature has first strike, trample, and haste.
//! {1}: If you control Equipment named Helm of Kaldra, Sword of Kaldra, and Shield of Kaldra,
//! create Kaldra, a legendary 4/4 colorless Avatar creature token. Attach those Equipment to it.
//! Equip {2}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static KALDRA: CardDef = unprinted_token(
    "Kaldra",
    Supertypes::LEGENDARY,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Avatar]),
    Colors::NONE,
    Some((4, 4)),
)
.card();

const HELM: Objects = your_equipment(&[EQUIPMENT, YOURS, Filter::Named("Helm of Kaldra")]);
const SWORD: Objects = your_equipment(&[EQUIPMENT, YOURS, Filter::Named("Sword of Kaldra")]);
const SHIELD: Objects = your_equipment(&[EQUIPMENT, YOURS, Filter::Named("Shield of Kaldra")]);
const ALL_THREE: Objects = your_equipment(&[
    EQUIPMENT,
    YOURS,
    Filter::AnyOf(&[
        Filter::Named("Helm of Kaldra"),
        Filter::Named("Sword of Kaldra"),
        Filter::Named("Shield of Kaldra"),
    ]),
]);
const EQUIPMENT: Filter = Filter::Subtype(Subtype::Equipment);
const YOURS: Filter = Filter::Whose(&Players::You);

const fn your_equipment(filters: &'static [Filter]) -> Objects {
    permanents(Filter::All(filters))
}

const fn at_least_one(objects: &'static Objects) -> Condition {
    Condition::Compare(
        Amount::Count(objects),
        Comparison::AtLeast,
        Amount::Fixed(1),
    )
}

pub static CARD: CardDef = Printed::HelmOfKaldra
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
                Modification::AddKeywords(Keywords::TRAMPLE),
                Modification::AddKeywords(Keywords::HASTE),
            ],
        }),
        Ability::activated(Cost::mana(mana("{1}"))).effect(&if_then(
            Condition::All(&[
                at_least_one(&HELM),
                at_least_one(&SWORD),
                at_least_one(&SHIELD),
            ]),
            &sequence(&[create_tokens(you(), &KALDRA, 1), attach(ALL_THREE, those())]),
        )),
        Ability::equip(mana("{2}")),
    ])
    .card()
    .creating(&[&KALDRA]);
