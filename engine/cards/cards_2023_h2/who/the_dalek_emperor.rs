// Generated from the card store by `just card header`: notes go below the end marker.
//! The Dalek Emperor {5}{B}{R}
//! Legendary Artifact Creature — Dalek, 6/6
//!
//! Affinity for Daleks (This spell costs {1} less to cast for each Dalek you control.)
//! Other Daleks you control have haste.
//! At the beginning of combat on your turn, each opponent faces a villainous choice — That player
//! sacrifices a creature of their choice, or you create a 3/3 black Dalek artifact creature token
//! with menace.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static DALEK: CardDef = Token::DalekToken.keywords(Keywords::MENACE).card();

/// "Dalek you control".
const YOUR_DALEK: Filter = Filter::All(&[Filter::Subtype(Subtype::Dalek), yours()]);
static AFFINITY: RuleChange =
    RuleChange::costs_less_for_each(&Amount::Count(&permanents(YOUR_DALEK)));

pub static CARD: CardDef = Printed::TheDalekEmperor
    .abilities(&[
        Ability::affinity(&AFFINITY),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(YOUR_DALEK)),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &for_each_player(
                each_opponent(),
                &villainous_choice(
                    that_player(),
                    &[
                        sacrifice_chosen(that_player(), creature(), 1),
                        create_tokens(you(), &DALEK, 1),
                    ],
                ),
            ),
        ),
    ])
    .card()
    .creating(&[&DALEK]);
