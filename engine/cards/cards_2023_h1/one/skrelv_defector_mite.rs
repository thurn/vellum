// Generated from the card store by `just card header`: notes go below the end marker.
//! Skrelv, Defector Mite {W}
//! Legendary Artifact Creature — Phyrexian Mite, 1/1
//!
//! Toxic 1 (Players dealt combat damage by this creature also get a poison counter.)
//! Skrelv can't block.
//! {W/P}, {T}: Choose a color. Another target creature you control gains toxic 1 and hexproof from
//! that color until end of turn. It can't be blocked by creatures of that color this turn. ({W/P}
//! can be paid with either {W} or 2 life.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkrelvDefectorMite
    .abilities(&[
        Ability::toxic(1),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::activated(Cost::of(mana("{W/P}"), &[CostPart::TAP]))
            .target(&TargetSpec::permanent(creature_you_control()).other())
            .effect(&sequence(&[
                choose_value(you(), ChosenKind::Color),
                modify(
                    target(),
                    &[
                        Modification::grant(0),
                        Modification::HexproofFromChosenColor,
                    ],
                    Duration::EndOfTurn,
                ),
                change_rule(
                    &const {
                        blocked_by(
                            target(),
                            BlockedBy::Matching(&Filter::Chosen(ChosenKind::Color)),
                        )
                    },
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .grants(&[Ability::toxic(1)])
    .card();
