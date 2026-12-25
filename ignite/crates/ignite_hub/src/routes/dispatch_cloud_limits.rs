//! How many cloud sessions each Claude account may have open. Each account has a limit of its own
//! ([`ignite_core::config::CloudPool::session_limits`]), so one that is full does not stop another.

use std::collections::BTreeMap;

use ignite_core::protocol::cloud::{CloudProvider, OpenCloudSession};
use ignite_core::protocol::hub::{MachineFree, Room};

/// The cloud places of the Claude account that an ask may start a session in.
pub(super) struct Places {
    account: String,
    pub open: u32,
    pub limit: u32,
}

impl Places {
    /// The places of the account `free` offers, or the one with the most free places when it
    /// offers several. An ask that offers none, such as a launcher that is backing off, is
    /// described by `claude`'s.
    pub fn of(
        free: &MachineFree,
        limits: &BTreeMap<String, u32>,
        sessions: &[OpenCloudSession],
    ) -> Self {
        let offers = free.room.iter().flat_map(|room| &room.providers);
        offers
            .filter(|offer| limits.contains_key(&offer.name))
            .map(|offer| Self::in_account(&offer.name, limits, sessions))
            .max_by_key(|places| places.limit.saturating_sub(places.open))
            .unwrap_or_else(|| Self::in_account(CloudProvider::Claude.as_str(), limits, sessions))
    }

    /// Why the account may start no session now, or `None` while it has a place.
    pub fn refusal(&self) -> Option<String> {
        let Self {
            account,
            open,
            limit,
        } = self;
        if *limit == 0 {
            Some(format!(
                "{account} is limited to 0 cloud sessions, so none start"
            ))
        } else {
            (open >= limit)
                .then(|| format!("{account} is at its cloud cap: {open} of {limit} sessions open"))
        }
    }

    fn in_account(
        account: &str,
        limits: &BTreeMap<String, u32>,
        sessions: &[OpenCloudSession],
    ) -> Self {
        Self {
            account: account.to_owned(),
            open: count_account(sessions, account),
            limit: limits.get(account).copied().unwrap_or_default(),
        }
    }
}

/// How many of `sessions` run in the Claude account `account`. One with no recorded account
/// predates the further accounts, so it is `claude`'s.
pub fn count_account(sessions: &[OpenCloudSession], account: &str) -> u32 {
    let open = sessions.iter().filter(|session| {
        session.provider == CloudProvider::Claude
            && session
                .account
                .as_deref()
                .unwrap_or(CloudProvider::Claude.as_str())
                == account
    });
    u32::try_from(open.count()).unwrap_or(u32::MAX)
}

/// The ask's room with only the offers of Claude accounts below their limits, so that ordinary queue dispatch (`dispatch_queue`)
/// handles Claude sessions only: automatic Codex Cloud dispatch runs separately under
/// `codex_sessions` before queue dispatch is reached.
pub(super) fn claude_room(
    free: &MachineFree,
    limits: &BTreeMap<String, u32>,
    sessions: &[OpenCloudSession],
) -> Option<Room> {
    let mut room = free.room.clone()?;
    room.providers.retain(|offer| {
        limits
            .get(&offer.name)
            .is_some_and(|&limit| count_account(sessions, &offer.name) < limit)
    });
    Some(room)
}
