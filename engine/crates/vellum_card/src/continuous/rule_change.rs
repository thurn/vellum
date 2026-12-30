//! Changes to the rules of the game rather than to objects' characteristics ([`RuleChange`]).

use super::PlayerRules;

pub mod ability_docs;
mod ability_sources;
mod about;
mod another_cost;
mod assigns;
pub mod attack_docs;
mod blocked_by;
pub mod cap_docs;
mod cause;
pub mod combat_cost_docs;
pub mod combat_docs;
pub mod cost_docs;
mod crew_power;
pub mod crewing_docs;
mod damaged_by_target;
mod equip;
pub mod exile_docs;
mod exiled;
mod first_spell;
mod governed;
pub mod graveyard_docs;
mod hand_size;
pub mod keyword_docs;
pub mod land_docs;
pub mod library_docs;
pub mod life_docs;
mod linked_cast;
pub mod loyalty_docs;
pub mod mana_docs;
mod named;
mod of_permanents;
pub mod opponent_docs;
pub mod permission_docs;
mod player_words;
mod record;
pub mod removal_docs;
mod seat_direction;
mod shared;
mod spell_cost;
mod spell_words;
pub mod step_docs;
pub mod trigger_docs;
pub mod turning_docs;
mod when;
mod words;
pub use ability_sources::AbilitySources;
pub use about::Group;
pub use another_cost::GraveyardCasts;
pub use assigns::Assigns;
pub use blocked_by::BlockedBy;
pub use cause::{TriggerCause, TriggerSources};
pub use crew_power::CrewPower;
pub use equip::EquipRule;
pub use exiled::ExiledCasts;
pub use first_spell::FirstKeyword;
pub use governed::Governed;
pub use hand_size::HandSize;
pub use linked_cast::LinkedCast;
pub use named::Named;
pub use of_permanents::PermanentRule;
pub use record::RuleChange;
pub use seat_direction::SeatDirection;
pub use shared::{
    CANT_BE_COUNTERED, DETAINED, GOADED, IGNORED, MANA_ONLY_FROM_LANDS, NEXT_SPELL_COSTS_LESS,
    NEXT_SPELL_HAS, NEXT_SPELL_LIFE_COST, NEXT_SPELL_OF_TYPE_FREE, NEXT_SPELL_REDUCTION,
    ONLY_CHOSEN_ATTACK, next_spell_of_type_free_rule, payment_keyword,
};
pub(crate) use shared::{next_spell_costs_less_rule, next_spell_has_rule};
pub use spell_cost::{AFFINITY_FOR_ARTIFACTS, SpellCost, UNDAUNTED};
pub use when::When;
