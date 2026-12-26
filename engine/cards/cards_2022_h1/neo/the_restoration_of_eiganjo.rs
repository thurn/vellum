// Generated from the card store by `just card header`: notes go below the end marker.
//! The Restoration of Eiganjo {2}{W}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter.)
//! I — Search your library for a basic Plains card, reveal it, put it into your hand, then shuffle.
//! II — You may discard a card. When you do, return target permanent card with mana value 2 or less
//! from your graveyard to the battlefield tapped.
//! III — Exile this Saga, then return it to the battlefield transformed under your control.
//!
//! Architect of Restoration
//! Enchantment Creature — Fox Monk, 3/4
//!
//! Vigilance
//! Whenever this creature attacks or blocks, create a 1/1 colorless Spirit creature token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: The Restoration of Eiganjo
static SPIRIT: CardDef = Token::SpiritTokenC11.card();
static MAKE_SPIRIT: Effect = create_tokens(you(), &SPIRIT, 1);
static DISCARD_ONE: Effect = discard(you(), 1);
static RETURNED: PutOnto = PutOnto {
    objects: target(),
    under: None,
    tapped: true,
    linked: false,
    attacking: None,
    counters: &[],
    changed: &[],
    attacking_if: None,
    counters_if: None,
};

pub static CARD: CardDef = card_with_shape(
    Card::TheRestorationOfEiganjo,
    PrintedShape::TheRestorationOfEiganjo,
    &[
        Printed::TheRestorationOfEiganjo.abilities(&[
            Ability::chapter(1).effect(&search(
                you(),
                Filter::All(&[
                    Filter::Supertypes(Supertypes::BASIC),
                    Filter::Subtype(Subtype::Plains),
                ]),
                Found::RevealToHand,
            )),
            Ability::chapter(2).effect(&sequence(&[
                may(you(), &DISCARD_ONE),
                reflexive(Condition::Did, 3),
            ])),
            Ability::chapter(3).effect(&sequence(&[
                exile(this()),
                return_transformed_under(those(), you()),
            ])),
            Ability::triggered(&Trigger::REFLEXIVE)
                .target(&TargetSpec::graveyard_card(Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    mana_value_at_most(2),
                    yours(),
                ])))
                .effect(&put_onto_battlefield(&RETURNED)),
        ]),
        Printed::ArchitectOfRestoration
            .keywords(Keywords::VIGILANCE)
            .abilities(&[
                whenever_attacks(&MAKE_SPIRIT),
                Ability::triggered(&Trigger::BLOCKS)
                    .effect(&MAKE_SPIRIT)
                    .in_paragraph_before(),
            ]),
    ],
)
.creating(&[&SPIRIT]);
