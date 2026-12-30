//! A requirement to attack one player whom the effect names as it begins, and a restriction on
//! attacking players it names.
//!
//! Implements: none. The parent module's rules.

use vellum_card::{Players, RuleChange};
use vellum_kernel::reference::Permanent;

use crate::fixed::Full;
use crate::layout::Layout;
use crate::state::{Continuous, Duration, Subject};

/// Starts a requirement to attack the player named during resolution, who is "that player", the
/// player an instruction before it chose ([`Players::Chosen`]), a player the spell or ability
/// targets ([`Players::Target`]) or its controller, "you" (see [CR 508.1d]):
/// "If the number of requirements that are being obeyed is fewer than the maximum possible
/// number of requirements that could be obeyed without disobeying any restrictions, the
/// declaration of attackers is illegal." The store keeps the seat with the affected creature. With
/// nobody chosen, or a target that has become illegal, there is no requirement.
///
/// [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
pub(crate) fn must_attack_named_player<L: Layout>(
    run: &mut crate::interpret::Run<'_, '_, L>,
    rule: &'static RuleChange,
    permanent: Permanent<L>,
    duration: Duration,
) -> Result<(), Full> {
    let player = if rule.players == Players::You {
        run.you()
    } else if matches!(rule.players, Players::Chosen | Players::Target(_)) {
        let named = run.scene().players(rule.players);
        let Some(player) = named.in_seat_order().next() else {
            return Ok(());
        };
        player
    } else {
        run.scene().that_player()
    };
    let (game, resolution) = run.resolving();
    let id = game
        .table
        .rule_id(rule)
        .expect("a rule change its ability names");
    let seat = u32::try_from(player.index()).expect("a seat index fits in u32");
    let change = Continuous::RuleBy(Subject::Object(permanent.into()), id, seat);
    crate::continuous::start(game, resolution, change, duration)
}

/// Starts a restriction that keeps `permanent` from attacking the opponents among `attacked`, or
/// planeswalkers they control (see [CR 508.1c]). Who they are is settled as the effect begins: the
/// store keeps an entry with the seat of each, which the declaration of attackers reads. The
/// effect's controller is no opponent of their own, and with no opponent there is no restriction.
///
/// [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
#[cold]
#[inline(never)]
pub(crate) fn cant_attack_named_players<L: Layout>(
    run: &mut crate::interpret::Run<'_, '_, L>,
    rule: &'static RuleChange,
    attacked: Players,
    permanent: Permanent<L>,
    duration: Duration,
) -> Result<(), Full> {
    let you = run.you();
    let barred = run.scene().players(attacked).without(you);
    for player in barred.in_seat_order() {
        let (game, resolution) = run.resolving();
        let id = game
            .table
            .rule_id(rule)
            .expect("a rule change its ability names");
        let seat = u32::try_from(player.index()).expect("a seat index fits in u32");
        let change = Continuous::RuleBy(Subject::Object(permanent.into()), id, seat);
        crate::continuous::start(game, resolution, change, duration)?;
    }
    Ok(())
}
