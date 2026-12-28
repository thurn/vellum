// Generated from the card store by `just card header`: notes go below the end marker.
//! Koloth, Tribble Hunter {3}{R}
//! Legendary Creature — Klingon Warrior Officer, 3/3
//!
//! At the beginning of your end step, each player creates two 1/1 white Tribble creature tokens
//! with "This token can't block."
//! All Tribbles get +1/+0 and are goaded. (They attack each combat if able and attack a player
//! other than you if able.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static TRIBBLE: CardDef = unprinted_token(
    "Tribble Token",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Tribble]),
    Colors::WHITE,
    Some((1, 1)),
)
.abilities(&[Ability::rule_change(&RuleChange {
    players: Players::You,
    what: Governed::Block(Objects::This),
    when: When::Never,
})])
.card();

pub static CARD: CardDef = Printed::KolothTribbleHunter
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&create_tokens(
            each_player(),
            &TRIBBLE,
            2,
        )),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::Subtype(Subtype::Tribble)),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::GoadedMatching(permanents(Filter::Subtype(Subtype::Tribble))),
            when: When::AsUsual,
        }),
    ])
    .card()
    .creating(&[&TRIBBLE]);
