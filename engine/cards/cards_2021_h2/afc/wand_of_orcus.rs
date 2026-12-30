// Generated from the card store by `just card header`: notes go below the end marker.
//! Wand of Orcus {2}{B}
//! Legendary Artifact — Equipment
//!
//! Whenever equipped creature attacks or blocks, it and Zombies you control gain deathtouch until
//! end of turn.
//! Whenever equipped creature deals combat damage to a player, create that many 2/2 black Zombie
//! creature tokens.
//! Equip {3}
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

// Token printings as made by: Wand of Orcus
static ZOMBIE: CardDef = Token::ZombieTokenB.card();

static BLOCKS: Trigger = Trigger::of(TriggerEvent::Blocks { what: None }, Subject::AttachedTo);
const ATTACKS_OR_BLOCKS: Trigger =
    Trigger::of(TriggerEvent::Attacks, Subject::AttachedTo).also(&BLOCKS);
static ZOMBIES: Objects = permanents(Filter::All(&[
    Filter::Subtype(Subtype::Zombie),
    Filter::Whose(&Players::You),
]));

pub static CARD: CardDef = Printed::WandOfOrcus
    .abilities(&[
        Ability::triggered(&ATTACKS_OR_BLOCKS).effect(&modify(
            Objects::And(&Objects::AttachedTo, &ZOMBIES),
            &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&create_tokens_arriving(
            you(),
            &ZOMBIE,
            Amount::Carried,
            Arrival::NONE,
        )),
        Ability::equip(mana("{3}")),
    ])
    .card()
    .creating(&[&ZOMBIE]);
