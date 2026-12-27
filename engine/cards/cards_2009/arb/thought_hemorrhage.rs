// Generated from the card store by `just card header`: notes go below the end marker.
//! Thought Hemorrhage {2}{B}{R}
//! Sorcery
//!
//! Choose a nonland card name. Target player reveals their hand. Thought Hemorrhage deals 3 damage
//! to that player for each card with the chosen name revealed this way. Search that player's
//! graveyard, hand, and library for all cards with that name and exile them. Then that player
//! shuffles.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONLAND: Filter = Filter::Not(&Filter::Types(Types::LAND));
const NAMED: Filter = Filter::Chosen(ChosenKind::CardName);

pub static CARD: CardDef = Printed::ThoughtHemorrhage
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            choose_name_among(you(), &NONLAND),
            reveal(hand_of(&target_player())),
            Effect::DealDamage {
                to: Recipients::Players(target_player()),
                amount: Amount::Times(
                    3,
                    &Amount::Count(&Objects::Matching(&Objects::Those, NAMED)),
                ),
            },
            search_zones(
                you(),
                &target_player(),
                &[Zone::Graveyard, Zone::Hand, Zone::Library],
                NAMED,
                Found::ExileAll,
            ),
        ]))])
    .card();
