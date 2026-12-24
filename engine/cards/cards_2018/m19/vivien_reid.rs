// Generated from the card store by `just card header`: notes go below the end marker.
//! Vivien Reid {3}{G}{G}
//! Legendary Planeswalker — Vivien, loyalty 5
//!
//! +1: Look at the top four cards of your library. You may reveal a creature or land card from
//! among them and put it into your hand. Put the rest on the bottom of your library in a random
//! order.
//! −3: Destroy target artifact, enchantment, or creature with flying.
//! −8: You get an emblem with "Creatures you control get +2/+2 and have vigilance, trample, and
//! indestructible."
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static EMBLEM: CardDef = card(
    "Vivien Reid Emblem",
    &[Face::EMPTY.abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[creature(), yours()])),
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[creature(), yours()])),
            condition: None,
            modifications: &[Modification::AddKeywords(
                Keywords::VIGILANCE
                    .union(Keywords::TRAMPLE)
                    .union(Keywords::INDESTRUCTIBLE),
            )],
        })
        .in_paragraph_before(),
    ])],
);

pub static CARD: CardDef = Printed::VivienReid
    .abilities(&[
        Ability::loyalty(1).effect(&dig(
            you(),
            4,
            Taken::Choose(&may_reveal_into_hand(Filter::Types(
                Types::CREATURE.union(Types::LAND),
            ))),
            LibraryOrder::Random,
        )),
        Ability::loyalty(-3)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::All(&[creature(), Filter::Keywords(Keywords::FLYING)]),
                ]),
            ))
            .effect(&destroy(target())),
        Ability::loyalty(-8).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .card()
    .creating(&[&EMBLEM]);
