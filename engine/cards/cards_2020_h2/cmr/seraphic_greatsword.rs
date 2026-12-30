// Generated from the card store by `just card header`: notes go below the end marker.
//! Seraphic Greatsword {1}{W}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+2.
//! Whenever equipped creature attacks the player with the most life or tied for most life, create a
//! 4/4 white Angel creature token with flying that's tapped and attacking that player.
//! Equip {4}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ANGEL: CardDef = Token::AngelToken.keywords(Keywords::FLYING).card();

static EQUIPPED_ATTACKS_THE_LEADER: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::AttachedTo,
)
.attacking(Players::MostLife);

pub static CARD: CardDef = Printed::SeraphicGreatsword
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::triggered(&EQUIPPED_ATTACKS_THE_LEADER).effect(&for_each_player(
            Players::DefendingPlayer,
            &create_tokens_arriving(
                you(),
                &ANGEL,
                Amount::Fixed(1),
                Arrival {
                    tapped: true,
                    attacking: Some(Attacking::ThatPlayer),
                    ..Arrival::NONE
                },
            ),
        )),
        Ability::equip(mana("{4}")),
    ])
    .card()
    .creating(&[&ANGEL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
