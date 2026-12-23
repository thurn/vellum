// Generated from the card store by `just card header`: notes go below the end marker.
//! Esper Origins {1}{G}
//! Sorcery
//!
//! Surveil 2. You gain 2 life. If this spell was cast from a graveyard, exile it, then put it onto
//! the battlefield transformed under its owner's control with a finality counter on it. (If a
//! creature with a finality counter on it would die, exile it instead.)
//! Flashback {3}{G} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
//!
//! Summon: Esper Maduin
//! Enchantment Creature — Saga Elemental, 4/4
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Reveal the top card of your library. If it's a permanent card, put it into your hand.
//! II — Add {G}{G}.
//! III — Other creatures you control get +2/+2 and gain trample until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::EsperOrigins,
    PrintedShape::EsperOrigins,
    &[
        Printed::EsperOrigins
            .casting(&[CastingOption::Flashback {
                cost: mana("{3}{G}"),
                parts: &[],
            }])
            .abilities(&[Ability::spell().effect(&sequence(&[
                surveil(you(), 2),
                gain_life(you(), 2),
                if_then(
                    Condition::CastFrom(Objects::This, Zone::Graveyard),
                    &sequence(&[
                        exile(this()),
                        return_transformed_with(those(), CounterKind::Finality, 1),
                    ]),
                ),
            ]))]),
        Printed::SummonEsperMaduin.abilities(&[
            Ability::chapter(1).effect(&sequence(&[
                reveal(top_of_library(&you(), 1)),
                if_then(
                    Condition::Is(those(), Filter::Types(Types::PERMANENT)),
                    &return_to_hand(those()),
                ),
            ])),
            Ability::chapter(2).effect(&add_mana_of_kind(
                you(),
                ManaColor::Green,
                Amount::Fixed(2),
            )),
            Ability::chapter(3).effect(&modify(
                Objects::Other(&permanents(creature_you_control())),
                &[
                    Modification::ModifyPt(2, 2),
                    Modification::AddKeywords(Keywords::TRAMPLE),
                ],
                Duration::EndOfTurn,
            )),
        ]),
    ],
);
