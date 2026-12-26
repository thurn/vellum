// Generated from the card store by `just card header`: notes go below the end marker.
//! Wake the Dragon {4}{B}{R}
//! Sorcery
//!
//! Create a 6/6 black and red Dragon creature token with flying, menace, and "Whenever this token
//! deals combat damage to a player, gain control of target artifact that player controls."
//! Flashback {6}{B}{R} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (unread 5117ffa63019, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Wake the Dragon
static DRAGON: CardDef = Token::DragonToken
    .keywords(Keywords::FLYING.union(Keywords::MENACE))
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(
                &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::ARTIFACT))
                    .that_player_controls(),
            )
            .effect(&modify(
                target(),
                &[Modification::Control],
                Duration::Indefinite,
            )),
    ])
    .card();

pub static CARD: CardDef = Printed::WakeTheDragon
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &DRAGON, 1))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{6}{B}{R}"),
        parts: &[],
    }])
    .card()
    .creating(&[&DRAGON]);
