// Generated from the card store by `just card header`: notes go below the end marker.
//! Splintering Wind {2}{G}{G}
//! Enchantment
//!
//! {2}{G}: This enchantment deals 1 damage to target creature. Create a 1/1 green Splinter creature
//! token. It has flying and "Cumulative upkeep {G}." When it leaves the battlefield, it deals 1
//! damage to you and each creature you control. (At the beginning of its controller's upkeep, that
//! player puts an age counter on it, then sacrifices it unless they pay its upkeep cost for each
//! age counter on it.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SPLINTER_LEAVES: Effect = Effect::DealDamage {
    to: Recipients::Both(you(), permanents(creature_you_control())),
    amount: Amount::Fixed(1),
};

static SPLINTER: CardDef = unprinted_token(
    "Splinter Token",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Splinter]),
    Colors::GREEN,
    Some((1, 1)),
)
.keywords(Keywords::FLYING)
.abilities(&[
    Ability::cumulative_upkeep(Cost::mana(mana("{G}"))),
    when_leaves(&SPLINTER_LEAVES),
])
.card();

pub static CARD: CardDef = Printed::SplinteringWind
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{G}")))
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(1),
            },
            create_tokens(you(), &SPLINTER, 1),
        ]))])
    .card()
    .creating(&[&SPLINTER]);
