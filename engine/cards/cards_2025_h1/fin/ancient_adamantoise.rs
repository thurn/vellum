// Generated from the card store by `just card header`: notes go below the end marker.
//! Ancient Adamantoise {5}{G}{G}{G}
//! Creature — Turtle, 8/20
//!
//! Vigilance, ward {3}
//! Damage isn't removed from this creature during cleanup steps.
//! All damage that would be dealt to you and other permanents you control is dealt to this creature
//! instead.
//! When this creature dies, exile it and create ten tapped Treasure tokens.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

/// "All damage that would be dealt to you and other permanents you control".
static YOURS: DamageMatch = DamageMatch {
    to: Some(Recipients::Both(
        Players::You,
        Objects::Other(&permanents(Filter::Whose(&Players::You))),
    )),
    ..DamageMatch::ANY
};

pub static CARD: CardDef = Printed::AncientAdamantoise
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::ward(Cost::mana(mana("{3}"))),
        Ability::rule_change(&KEEPS_DAMAGE),
        Ability::replacing(&Replacement::redirects_damage_matching(
            &YOURS,
            Objects::This,
        )),
        Ability::triggered(&Trigger::DIES).effect(&sequence(&[
            exile(Objects::TriggeredOnIn(Zone::Graveyard)),
            create_tapped_tokens(you(), &TREASURE, 10),
        ])),
    ])
    .card()
    .creating(&[&TREASURE]);
