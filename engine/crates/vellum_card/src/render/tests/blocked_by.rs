//! "Can't be blocked by", "except by" and "by more than" ([`crate::Governed::BlockedBy`]):
//! each form as a creature's static ability, said of other creatures, and from a resolving
//! spell for a turn.

use super::render_creature_rule;
use crate::continuous::{BlockedBy, Duration, RuleChange};
use crate::effect::{Effect, Objects};
use crate::filter::Filter;
use crate::filter::stat::power_at_most;
use crate::ids::Zone;
use crate::phrases::blocked_by;
use crate::render::render_ability;
use crate::target::TargetSpec;
use crate::{Ability, Keywords, Subtype, Types};

#[test]
fn each_form_renders_as_oracle_prints_it() {
    static WALLS: RuleChange = blocked_by(
        Objects::This,
        BlockedBy::Matching(&Filter::Subtype(Subtype::Wall)),
    );
    static SMALL: RuleChange = blocked_by(Objects::This, BlockedBy::Matching(&power_at_most(2)));
    static FLIERS: RuleChange = blocked_by(
        Objects::This,
        BlockedBy::OnlyMatching(&Filter::Keywords(Keywords::FLYING)),
    );
    static ONE: RuleChange = blocked_by(Objects::This, BlockedBy::AtMost(1));
    static TWO: RuleChange = blocked_by(Objects::This, BlockedBy::AtMost(2));
    static THREE: RuleChange = blocked_by(Objects::This, BlockedBy::AtLeast(3));
    assert_eq!(
        render_creature_rule(&WALLS),
        "This creature can't be blocked by Walls."
    );
    assert_eq!(
        render_creature_rule(&SMALL),
        "This creature can't be blocked by creatures with power 2 or less."
    );
    assert_eq!(
        render_creature_rule(&FLIERS),
        "This creature can't be blocked except by creatures with flying."
    );
    assert_eq!(
        render_creature_rule(&ONE),
        "This creature can't be blocked by more than one creature."
    );
    assert_eq!(
        render_creature_rule(&TWO),
        "This creature can't be blocked by more than two creatures."
    );
    assert_eq!(
        render_creature_rule(&THREE),
        "This creature can't be blocked except by three or more creatures."
    );
}

#[test]
fn said_of_other_creatures_it_names_them() {
    static YOURS: RuleChange = blocked_by(
        Objects::All {
            zone: Zone::Battlefield,
            filter: crate::phrases::creature_you_control(),
        },
        BlockedBy::GreaterPower,
    );
    assert_eq!(
        render_creature_rule(&YOURS),
        "Creatures you control can't be blocked by creatures with greater power."
    );
}

#[test]
fn a_resolved_restriction_lasts_this_turn() {
    static CREATURE: TargetSpec = TargetSpec::permanent(Filter::Types(Types::CREATURE));
    static ONE: RuleChange =
        blocked_by(Objects::Target(crate::SpecIx::new(0)), BlockedBy::AtMost(1));
    static THIS_TURN: Effect = Effect::ChangeRule {
        rule: &ONE,
        duration: Duration::EndOfTurn,
    };
    assert_eq!(
        render_ability(&Ability::spell().target(&CREATURE).effect(&THIS_TURN)),
        "Target creature can't be blocked this turn by more than one creature."
    );
}
