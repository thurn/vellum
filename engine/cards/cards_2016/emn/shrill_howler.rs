// Generated from the card store by `just card header`: notes go below the end marker.
//! Shrill Howler {2}{G}
//! Creature — Werewolf Horror, 3/1
//!
//! Creatures with power less than this creature's power can't block it.
//! {5}{G}: Transform this creature.
//!
//! Howling Chorus
//! Creature — Eldrazi Werewolf, 3/5
//!
//! Creatures with power less than this creature's power can't block it.
//! Whenever this creature deals combat damage to a player, create a 3/2 colorless Eldrazi Horror
//! creature token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Shrill Howler // Howling Chorus
static ELDRAZI_HORROR: CardDef = Token::EldraziHorrorToken.card();

pub static CARD: CardDef = card_with_shape(
    Card::ShrillHowler,
    PrintedShape::ShrillHowler,
    &[
        Printed::ShrillHowler
            .abilities(&[
                Ability::rule_change(&blocked_by(Objects::This, BlockedBy::LesserPower)),
                Ability::activated(Cost::mana(mana("{5}{G}"))).effect(&transform(this())),
            ])
            .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])]),
        Printed::HowlingChorus
            .abilities(&[
                Ability::rule_change(&blocked_by(Objects::This, BlockedBy::LesserPower)),
                Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
                    .effect(&create_tokens(you(), &ELDRAZI_HORROR, 1)),
            ])
            .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])]),
    ],
)
.creating(&[&ELDRAZI_HORROR]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
