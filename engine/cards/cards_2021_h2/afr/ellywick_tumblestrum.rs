// Generated from the card store by `just card header`: notes go below the end marker.
//! Ellywick Tumblestrum {2}{G}{G}
//! Legendary Planeswalker — Ellywick, loyalty 4
//!
//! +1: Venture into the dungeon. (Enter the first room or advance to the next room.)
//! −2: Look at the top six cards of your library. You may reveal a creature card from among them
//! and put it into your hand. If it's legendary, you gain 3 life. Put the rest on the bottom of
//! your library in a random order.
//! −7: You get an emblem with "Creatures you control have trample and haste and get +2/+2 for each
//! differently named dungeon you've completed."
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TWO_FOR_EACH_DUNGEON: Amount =
    Amount::Times(2, &Amount::CompletedDungeonsDistinct(Players::You));

pub static EMBLEM: CardDef = card(
    "Ellywick Tumblestrum Emblem",
    &[Face::EMPTY.abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(creature_you_control()),
            condition: None,
            modifications: &[Modification::AddKeywords(
                Keywords::TRAMPLE.union(Keywords::HASTE),
            )],
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(creature_you_control()),
            condition: None,
            modifications: &[Modification::ModifyPtBy {
                power: &TWO_FOR_EACH_DUNGEON,
                toughness: &TWO_FOR_EACH_DUNGEON,
                signs: PtSigns::Plus,
            }],
        })
        .in_paragraph_before(),
    ])],
);

pub static CARD: CardDef = Printed::EllywickTumblestrum
    .abilities(&[
        Ability::loyalty(1).effect(&venture(you())),
        Ability::loyalty(-2).effect(&sequence(&[
            dig(
                you(),
                6,
                Taken::Choose(&may_reveal_into_hand(creature())),
                LibraryOrder::Random,
            ),
            if_then(
                Condition::Is(those(), Filter::Supertypes(Supertypes::LEGENDARY)),
                &gain_life(you(), 3),
            ),
        ])),
        Ability::loyalty(-7).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .card()
    .creating(&[
        &crate::tafr::lost_mine_of_phandelver::CARD,
        &crate::tafr::dungeon_of_the_mad_mage::CARD,
        &crate::tafr::tomb_of_annihilation::CARD,
        &EMBLEM,
    ]);
