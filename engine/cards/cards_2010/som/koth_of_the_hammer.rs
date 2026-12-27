// Generated from the card store by `just card header`: notes go below the end marker.
//! Koth of the Hammer {2}{R}{R}
//! Legendary Planeswalker — Koth, loyalty 3
//!
//! +1: Untap target Mountain. It becomes a 4/4 red Elemental creature until end of turn. It's still
//! a land.
//! −2: Add {R} for each Mountain you control.
//! −5: You get an emblem with "Mountains you control have '{T}: This land deals 1 damage to any
//! target.'"
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static EMBLEM: CardDef = card(
    "Koth of the Hammer Emblem",
    &[Face::EMPTY
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Mountain),
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        })])
        .grants(&[Ability::activated(Cost::TAP)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1))])],
);

pub static CARD: CardDef = Printed::KothOfTheHammer
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Mountain),
            ))
            .effect(&sequence(&[
                Effect::Untap(target()),
                modify(
                    target(),
                    &[
                        Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                        Modification::SetColors(Colors::RED),
                        Modification::AddTypes(Types::CREATURE),
                        Modification::AddSubtype(Subtype::Elemental),
                    ],
                    Duration::EndOfTurn,
                ),
                modify(
                    target(),
                    &[Modification::AddTypes(Types::LAND)],
                    Duration::EndOfTurn,
                ),
            ])),
        // A loyalty ability is never a mana ability (CR 605.1a), so it uses the stack.
        Ability::activated(Cost::loyalty(-2)).effect(&add_mana_of_kind(
            you(),
            ManaColor::Red,
            Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Mountain),
                Filter::Whose(&Players::You),
            ]))),
        )),
        Ability::activated(Cost::loyalty(-5)).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&EMBLEM]);
