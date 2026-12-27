// Generated from the card store by `just card header`: notes go below the end marker.
//! Arlinn Kord {2}{R}{G}
//! Legendary Planeswalker — Arlinn, loyalty 3
//!
//! +1: Until end of turn, up to one target creature gets +2/+2 and gains vigilance and haste.
//! 0: Create a 2/2 green Wolf creature token. Transform Arlinn Kord.
//!
//! Arlinn, Embraced by the Moon
//! Legendary Planeswalker — Arlinn
//!
//! +1: Creatures you control get +1/+1 and gain trample until end of turn.
//! −1: Arlinn deals 3 damage to any target. Transform Arlinn.
//! −6: You get an emblem with "Creatures you control have haste and '{T}: This creature deals
//! damage equal to its power to any target.'"
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

static WOLF: CardDef = Token::WolfToken.card();

pub static EMBLEM: CardDef = card(
    "Arlinn, Embraced by the Moon Emblem",
    &[Face::EMPTY
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: permanents(creature_you_control()),
            condition: None,
            modifications: &[
                Modification::AddKeywords(Keywords::HASTE),
                Modification::grant(0),
            ],
        })])
        .grants(&[Ability::activated(Cost::TAP)
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Power(Objects::This),
            })])],
);

pub static CARD: CardDef = card_with_shape(
    Card::ArlinnKord,
    PrintedShape::ArlinnKord,
    &[
        Printed::ArlinnKord.abilities(&[
            Ability::activated(Cost::loyalty(1))
                .target(&TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::Types(Types::CREATURE),
                ))
                .effect(&modify(
                    target(),
                    &[
                        Modification::ModifyPt(2, 2),
                        Modification::AddKeywords(Keywords::VIGILANCE.union(Keywords::HASTE)),
                    ],
                    Duration::EndOfTurn,
                )),
            Ability::activated(Cost::loyalty(0)).effect(&sequence(&[
                create_tokens(you(), &WOLF, 1),
                transform(this()),
            ])),
        ]),
        Printed::ArlinnEmbracedByTheMoon
            .abilities(&[
                Ability::activated(Cost::loyalty(1)).effect(&modify(
                    permanents(creature_you_control()),
                    &[
                        Modification::ModifyPt(1, 1),
                        Modification::AddKeywords(Keywords::TRAMPLE),
                    ],
                    Duration::EndOfTurn,
                )),
                Ability::activated(Cost::loyalty(-1))
                    .target(&TargetSpec::any_target())
                    .effect(&sequence(&[
                        deal_damage_to_any_target(3),
                        transform(this()),
                    ])),
                Ability::activated(Cost::loyalty(-6)).effect(&get_emblem(you(), &EMBLEM)),
            ])
            .wordings(&[
                Wording::of(1).refers(&[(1, Reference::Name)]),
                Wording::of(2).refers(&[(1, Reference::It)]),
            ]),
    ],
)
.creating(&[&WOLF, &EMBLEM]);
