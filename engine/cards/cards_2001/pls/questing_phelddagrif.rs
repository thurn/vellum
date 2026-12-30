// Generated from the card store by `just card header`: notes go below the end marker.
//! Questing Phelddagrif {1}{G}{W}{U}
//! Creature — Phelddagrif, 4/4
//!
//! {G}: This creature gets +1/+1 until end of turn. Target opponent creates a 1/1 green Hippo
//! creature token.
//! {W}: This creature gains protection from black and from red until end of turn. Target opponent
//! gains 2 life.
//! {U}: This creature gains flying until end of turn. Target opponent may draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static HIPPO: CardDef = unprinted_token(
    "Hippo Token",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Hippo]),
    Colors::GREEN,
    Some((1, 1)),
)
.card();

pub static CARD: CardDef = Printed::QuestingPhelddagrif
    .abilities(&[
        Ability::activated(Cost::mana(mana("{G}")))
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                modify(this(), &[Modification::ModifyPt(1, 1)], Duration::EndOfTurn),
                create_tokens(target_player(), &HIPPO, 1),
            ])),
        Ability::activated(Cost::mana(mana("{W}")))
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                modify(
                    this(),
                    &[Modification::AddProtection(Protection::Colors(
                        Colors::BLACK.union(Colors::RED),
                    ))],
                    Duration::EndOfTurn,
                ),
                gain_life(target_player(), 2),
            ])),
        Ability::activated(Cost::mana(mana("{U}")))
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                modify(
                    this(),
                    &[Modification::AddKeywords(Keywords::FLYING)],
                    Duration::EndOfTurn,
                ),
                may(target_player(), &draw(target_player(), 1)),
            ])),
    ])
    .card()
    .creating(&[&HIPPO]);
