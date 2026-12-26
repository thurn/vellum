// Generated from the card store by `just card header`: notes go below the end marker.
//! Kolvori, God of Kinship {2}{G}{G}
//! Legendary Creature — God, 2/4
//!
//! As long as you control three or more legendary creatures, Kolvori gets +4/+2 and has vigilance.
//! {1}{G}, {T}: Look at the top six cards of your library. You may reveal a legendary creature card
//! from among them and put it into your hand. Put the rest on the bottom of your library in a
//! random order.
//!
//! The Ringhart Crest {1}{G}
//! Legendary Artifact
//!
//! As The Ringhart Crest enters, choose a creature type.
//! {T}: Add {G}. Spend this mana only to cast a creature spell of the chosen type or a legendary
//! creature spell.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LEGENDARY_CREATURE: Filter =
    Filter::All(&[creature(), Filter::Supertypes(Supertypes::LEGENDARY)]);

static FOR_THE_TYPE_OR_A_LEGEND: ManaRestriction = ManaRestriction {
    cast: Filter::AnyOf(&[
        Filter::All(&[creature(), Filter::Chosen(ChosenKind::CreatureType)]),
        LEGENDARY_CREATURE,
    ]),
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

pub static CARD: CardDef = card_with_shape(
    Card::KolvoriGodOfKinship,
    PrintedShape::KolvoriGodOfKinship,
    &[
        Printed::KolvoriGodOfKinship.abilities(&[
            Ability::static_ability(&LayerSpec {
                affected: Objects::This,
                condition: Some(Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        creature(),
                        Filter::Supertypes(Supertypes::LEGENDARY),
                        Filter::Whose(&Players::You),
                    ]))),
                    Comparison::AtLeast,
                    Amount::Fixed(3),
                )),
                modifications: &[
                    Modification::ModifyPt(4, 2),
                    Modification::AddKeywords(Keywords::VIGILANCE),
                ],
            }),
            Ability::activated(Cost::of(mana("{1}{G}"), &[CostPart::TAP])).effect(&dig(
                you(),
                6,
                Taken::Choose(&may_reveal_into_hand(LEGENDARY_CREATURE)),
                LibraryOrder::Random,
            )),
        ]),
        Printed::TheRinghartCrest.abilities(&[
            Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
            Ability::tap_for_mana(ManaSet::one(ManaColor::Green))
                .spent_only(&FOR_THE_TYPE_OR_A_LEGEND),
        ]),
    ],
);
