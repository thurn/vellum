//! "If it was foretold", "if the gift was promised": whether a spell's madness, blitz,
//! foretell, bargain, gift, spectacle, surge, web-slinging, sneak, evidence, mayhem,
//! freerunning, unnamed additional cost or unnamed cost from a graveyard was paid, as the cards with those keywords ask it.
//!
//! No casting option has these kinds yet, so a card that asks would not pass the checks of
//! its definition. The abilities are rendered alone.

use crate::effect::build::{draw, you};
use crate::render::render_ability_read;
use crate::{
    Ability, CastingKind, Condition, Effect, Filter, Players, RuleChange, SpellCost, Trigger, Words,
};

static DRAW: Effect = draw(you(), 1);

/// For each kind, a cast trigger that draws a card if its cost was paid, and one that draws if
/// it wasn't.
static ASKS: [(CastingKind, Ability, Ability, &str, &str); 16] = {
    const fn paid(condition: &'static Condition) -> Ability {
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .only_if(condition)
            .effect(&DRAW)
    }
    [
        (
            CastingKind::Madness,
            paid(&Condition::Paid(CastingKind::Madness)),
            paid(&Condition::Not(&Condition::Paid(CastingKind::Madness))),
            "its madness cost was paid",
            "its madness cost wasn't paid",
        ),
        (
            CastingKind::Blitz,
            paid(&Condition::Paid(CastingKind::Blitz)),
            paid(&Condition::Not(&Condition::Paid(CastingKind::Blitz))),
            "its blitz cost was paid",
            "its blitz cost wasn't paid",
        ),
        (
            CastingKind::Foretell,
            paid(&Condition::Paid(CastingKind::Foretell)),
            paid(&Condition::Not(&Condition::Paid(CastingKind::Foretell))),
            "it was foretold",
            "it wasn't foretold",
        ),
        (
            CastingKind::Bargain,
            paid(&Condition::Paid(CastingKind::Bargain)),
            paid(&Condition::Not(&Condition::Paid(CastingKind::Bargain))),
            "it was bargained",
            "it wasn't bargained",
        ),
        (
            CastingKind::Teamwork,
            paid(&Condition::Paid(CastingKind::Teamwork)),
            paid(&Condition::Not(&Condition::Paid(CastingKind::Teamwork))),
            "it was cast using teamwork",
            "it wasn't cast using teamwork",
        ),
        (
            CastingKind::Gift,
            paid(&Condition::Paid(CastingKind::Gift)),
            paid(&Condition::Not(&Condition::Paid(CastingKind::Gift))),
            "the gift was promised",
            "the gift wasn't promised",
        ),
        (
            CastingKind::Spectacle,
            paid(&Condition::Paid(CastingKind::Spectacle)),
            paid(&Condition::Not(&Condition::Paid(CastingKind::Spectacle))),
            "its spectacle cost was paid",
            "its spectacle cost wasn't paid",
        ),
        (
            CastingKind::Surge,
            paid(&Condition::Paid(CastingKind::Surge)),
            paid(&Condition::Not(&Condition::Paid(CastingKind::Surge))),
            "its surge cost was paid",
            "its surge cost wasn't paid",
        ),
        (
            CastingKind::WebSlinging,
            paid(&Condition::Paid(CastingKind::WebSlinging)),
            paid(&Condition::Not(&Condition::Paid(CastingKind::WebSlinging))),
            "it was cast using web-slinging",
            "it wasn't cast using web-slinging",
        ),
        (
            CastingKind::Sneak,
            paid(&Condition::Paid(CastingKind::Sneak)),
            paid(&Condition::Not(&Condition::Paid(CastingKind::Sneak))),
            "its sneak cost was paid",
            "its sneak cost wasn't paid",
        ),
        (
            CastingKind::Evidence,
            paid(&Condition::Paid(CastingKind::Evidence)),
            paid(&Condition::Not(&Condition::Paid(CastingKind::Evidence))),
            "evidence was collected",
            "evidence wasn't collected",
        ),
        (
            CastingKind::Additional,
            paid(&Condition::Paid(CastingKind::Additional)),
            paid(&Condition::Not(&Condition::Paid(CastingKind::Additional))),
            "this spell's additional cost was paid",
            "this spell's additional cost wasn't paid",
        ),
        (
            CastingKind::Mayhem,
            paid(&Condition::Paid(CastingKind::Mayhem)),
            paid(&Condition::Not(&Condition::Paid(CastingKind::Mayhem))),
            "its mayhem cost was paid",
            "its mayhem cost wasn't paid",
        ),
        (
            CastingKind::Freerunning,
            paid(&Condition::Paid(CastingKind::Freerunning)),
            paid(&Condition::Not(&Condition::Paid(CastingKind::Freerunning))),
            "its freerunning cost was paid",
            "its freerunning cost wasn't paid",
        ),
        (
            CastingKind::FromGraveyard,
            paid(&Condition::Paid(CastingKind::FromGraveyard)),
            paid(&Condition::Not(&Condition::Paid(
                CastingKind::FromGraveyard,
            ))),
            "you do",
            "you don't",
        ),
        (
            CastingKind::Prowl,
            paid(&Condition::Paid(CastingKind::Prowl)),
            paid(&Condition::Not(&Condition::Paid(CastingKind::Prowl))),
            "its prowl cost was paid",
            "its prowl cost wasn't paid",
        ),
    ]
};

#[test]
fn the_later_casting_kinds_render_in_oracle_wording() {
    for (kind, if_paid, if_unpaid, paid, unpaid) in &ASKS {
        assert_eq!(
            render_ability_read(if_paid, &Words::NONE),
            format!("When you cast this spell, if {paid}, draw a card."),
            "{kind:?}"
        );
        assert_eq!(
            render_ability_read(if_unpaid, &Words::NONE),
            format!("When you cast this spell, if {unpaid}, draw a card."),
            "{kind:?}"
        );
    }
}

#[test]
fn a_spells_own_cost_asks_whether_it_is_bargained_as_it_is_cast() {
    static LESS: RuleChange =
        RuleChange::spell_costs(Players::You, Filter::Any, SpellCost::Less(2));
    static BARGAINED: Ability = Ability::rule_change(&LESS)
        .on_the_stack()
        .only_if(&Condition::Paid(CastingKind::Bargain));
    static NOT: Ability = Ability::rule_change(&LESS)
        .on_the_stack()
        .only_if(&Condition::Not(&Condition::Paid(CastingKind::Bargain)));
    for (ability, asked) in [(&BARGAINED, "it's bargained"), (&NOT, "it isn't bargained")] {
        assert_eq!(
            render_ability_read(ability, &Words::NONE),
            format!("This spell costs {{2}} less to cast if {asked}.")
        );
    }
}
