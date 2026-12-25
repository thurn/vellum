// Generated from the card store by `just card header`: notes go below the end marker.
//! Brimstone Roundup {1}{R}
//! Enchantment
//!
//! Whenever you cast your second spell each turn, create a 1/1 red Mercenary creature token with
//! "{T}: Target creature you control gets +1/+0 until end of turn. Activate only as a sorcery."
//! Plot {2}{R} (You may pay {2}{R} and exile this card from your hand. Cast it as a sorcery on a
//! later turn without paying its mana cost. Plot only as a sorcery.)
// End of the generated card header.
// Provisional (unread 0f32791e7cf5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Brimstone Roundup
static MERCENARY: CardDef = Token::MercenaryToken
    .abilities(&[Ability::activated(Cost::TAP)
        .as_a_sorcery()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))])
    .card();

pub static CARD: CardDef = Printed::BrimstoneRoundup
    .abilities(&[
        Ability::triggered(
            &Trigger::casts(Players::You, Filter::Any).numbered(CastNumber::ByCaster(2)),
        )
        .effect(&create_tokens(you(), &MERCENARY, 1)),
        Ability::plot(mana("{2}{R}")),
    ])
    .card()
    .creating(&[&MERCENARY]);
