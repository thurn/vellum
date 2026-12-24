// Generated from the card store by `just card header`: notes go below the end marker.
//! Ojer Kaslem, Deepest Growth {3}{G}{G}
//! Legendary Creature — God, 6/5
//!
//! Trample
//! Whenever Ojer Kaslem deals combat damage to a player, reveal that many cards from the top of
//! your library. You may put a creature card and/or a land card from among them onto the
//! battlefield. Put the rest on the bottom in a random order.
//! When Ojer Kaslem dies, return it to the battlefield tapped and transformed under its owner's
//! control.
//!
//! Temple of Cultivation
//! Land
//!
//! (Transforms from Ojer Kaslem, Deepest Growth.)
//! {T}: Add {G}.
//! {2}{G}, {T}: Transform this land. Activate only if you control ten or more permanents and only
//! as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TEN_PERMANENTS: Condition = Condition::Compare(
    Amount::Count(&Objects::All {
        zone: Zone::Battlefield,
        filter: yours(),
    }),
    Comparison::AtLeast,
    Amount::Fixed(10),
);

pub static CARD: CardDef = card_with_shape(
    Card::OjerKaslemDeepestGrowth,
    PrintedShape::OjerKaslemDeepestGrowth,
    &[
        Printed::OjerKaslemDeepestGrowth
            .keywords(Keywords::TRAMPLE)
            .abilities(&[
                Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(
                    &Effect::Dig {
                        player: you(),
                        library: None,
                        look: carried(),
                        take: Taken::OneOfEach(
                            &Filter::AnyOf(&[creature(), land()]),
                            PutTo::Battlefield { tapped: false },
                        ),
                        top: 0,
                        top_optional: false,
                        rest: LibraryRest::Bottom(LibraryOrder::Random),
                    },
                ),
                Ability::triggered(&Trigger::DIES)
                    .effect(&return_transformed_tapped(this_card_in_graveyard())),
            ]),
        Printed::TempleOfCultivation.abilities(&[
            Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
            Ability::activated(Cost::of(mana("{2}{G}"), &[CostPart::TAP]))
                .only_if(&TEN_PERMANENTS)
                .as_a_sorcery()
                .effect(&transform(this())),
        ]),
    ],
);
