// Generated from the card store by `just card header`: notes go below the end marker.
//! Archon of Sun's Grace {2}{W}{W}
//! Creature — Archon, 3/4
//!
//! Flying
//! Lifelink (Damage dealt by this creature also causes you to gain that much life.)
//! Pegasus creatures you control have lifelink.
//! Constellation — Whenever an enchantment you control enters, create a 2/2 white Pegasus creature
//! token with flying.
// End of the generated card header.
// Phase draft 94e2d97a72f4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Archon of Sun's Grace
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ])),
);
static PEGASUS: CardDef = Token::PegasusToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::ArchonOfSunsGrace
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Pegasus),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::LIFELINK)],
        }),
        Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &PEGASUS, 1)),
    ])
    .flavor_words(&[FlavorWord::new(1, "Constellation")])
    .card()
    .creating(&[&PEGASUS]);
