// Generated from the card store by `just card header`: notes go below the end marker.
//! Summon: Knights of Round {6}{W}{W}
//! Enchantment Creature — Saga Knight, 3/3
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after V.)
//! I, II, III, IV — Create three 2/2 white Knight creature tokens.
//! V — Ultimate End — Other creatures you control get +2/+2 until end of turn. Put an
//! indestructible counter on each of them.
//! Indestructible
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Summon: Knights of Round
static KNIGHT: CardDef = Token::KnightToken.card();

/// "Other creatures you control."
const OTHERS: Objects = Objects::Other(&permanents(creature_you_control()));

pub static CARD: CardDef = Printed::SummonKnightsOfRound
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        Ability::chapters::<1, 4>().effect(&create_tokens(you(), &KNIGHT, 3)),
        Ability::chapter(5).effect(&sequence(&[
            modify(OTHERS, &[Modification::ModifyPt(2, 2)], Duration::EndOfTurn),
            add_counters(OTHERS, CounterKind::Indestructible, 1),
        ])),
    ])
    .flavor_words(&[FlavorWord::new(1, "Ultimate End")])
    .card()
    .creating(&[&KNIGHT]);
