//! A card definition written back as Oracle-style rules text ([`render()`]), for tools and the UI.
//! It is a crate of its own because no card file, kernel or rules code uses it, so an edit to its
//! wording compiles none of them.

mod render;

pub use render::{
    counter_payment, mana_text, mobilize_trigger_label, opponents_exiled_counter_card,
    outlast_label, own_counters_paid, render, render_ability, render_ability_of,
    render_ability_of_read, render_ability_read, render_activation_of, render_activation_part,
    render_anchor, render_any_number, render_beheld, render_beheld_objects,
    render_by_choice_option, render_card_filter, render_card_filter_plural,
    render_card_filter_with_x, render_cast_choice, render_cast_condition, render_casting_option,
    render_chapter, render_choosable, render_chosen_modes, render_cost, render_cost_cards,
    render_cost_permanents, render_cost_spells, render_counters, render_counters_among,
    render_counters_taken, render_created_tokens, render_damage_source, render_discarded_as_enters,
    render_divided_recipients, render_entry_nouns, render_face, render_face_read,
    render_flash_permission, render_form, render_gift, render_given_up, render_granted_ability,
    render_instruction, render_keyword, render_keywords, render_materials, render_mode,
    render_modify_option, render_optional_card_filter, render_optional_target_subject,
    render_permanent_of_color, render_tapped_permanents, render_tapped_sharing_a_type,
    render_target_subject, render_unless_counter, render_untapped_permanents, render_upkeep_action,
    trigger_keyword_label, with_article,
};

// The templates name the vocabulary's modules and types as `crate::`, whichever of them they use.
#[allow(clippy::wildcard_imports)]
use vellum_card::*;
