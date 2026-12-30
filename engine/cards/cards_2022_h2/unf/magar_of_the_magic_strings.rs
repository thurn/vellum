// Generated from the card store by `just card header`: notes go below the end marker.
//! Magar of the Magic Strings {1}{B}{R}
//! Legendary Creature — Minotaur Performer, 3/3
//!
//! {1}{B}{R}: Note the name of target instant or sorcery card in your graveyard and put it onto the
//! battlefield face down. It's a 3/3 creature with "Whenever this creature deals combat damage to a
//! player, you may create a copy of the card with the noted name. You may cast the copy without
//! paying its mana cost" and "If this creature would leave the battlefield, exile it instead of
//! putting it anywhere else."
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::FaceDownSpecIx;

/// "Note the name of target instant or sorcery card in your graveyard and put it onto the battlefield
/// face down. It's a 3/3 creature with ...", whose abilities are the face-down characteristics that
/// [`FaceDownSpecIx::NOTED_NAME_3_3`] lists.
static ANIMATE: KeywordEffect = KeywordEffect::FaceDown(FaceDownEffect::PutFaceDownWithNotedName {
    objects: target(),
    way: FaceDownWay::CreatureWithAbilities(FaceDownSpecIx::NOTED_NAME_3_3),
});

pub static CARD: CardDef = Printed::MagarOfTheMagicStrings
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{B}{R}")))
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            instant_or_sorcery(),
            Filter::Whose(&Players::You),
        ])))
        .effect(&Effect::Keyword(&ANIMATE))])
    .card();
