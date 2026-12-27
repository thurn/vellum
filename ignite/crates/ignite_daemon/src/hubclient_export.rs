//! Reading a complete ticket export over the private API, and when the hub last backed it up.

use std::time::Duration;

use ignite_core::protocol::tickets::NewestSnapshot;
use ignite_core::time::Timestamp;

use super::{HubClient, MAX_EXPORT_BYTES, REQUEST_TIMEOUT, Result, TicketId, WholeTicket, decode};

/// A page can include one ticket whose history takes longer than an ordinary request to
/// download, even when the hub answers immediately and the connection is making progress.
const EXPORT_TIMEOUT: Duration = Duration::from_mins(5);

impl HubClient {
    /// When the hub took its newest completed snapshot (`GET /snapshots/newest`).
    pub fn newest_snapshot(&self) -> Result<Option<Timestamp>> {
        let reply: NewestSnapshot = self.get("/snapshots/newest", &[])?;
        Ok(reply.at)
    }

    /// `GET /export`, whose body is JSON Lines: one whole ticket per line.
    pub(super) fn export_tickets(
        &self,
        after: Option<&TicketId>,
        ids: &[TicketId],
    ) -> Result<Vec<WholeTicket>> {
        let mut query: Vec<(&str, String)> = ids.iter().map(|id| ("id", id.to_string())).collect();
        if let Some(after) = after {
            query.push(("after", after.to_string()));
        }
        let url = format!("{}/export", self.base);
        let answer = self.with_retries("/export", Some(MAX_EXPORT_BYTES), || {
            let mut request = self.authorized(self.agent.get(&url));
            for (key, value) in &query {
                request = request.query(*key, value);
            }
            request
                .config()
                .timeout_global(Some(EXPORT_TIMEOUT))
                .timeout_connect(Some(REQUEST_TIMEOUT))
                .timeout_per_read(Some(REQUEST_TIMEOUT))
                .build()
                .call()
        })?;
        let body = self.ok("/export", answer)?.body;
        body.split(|byte| *byte == b'\n')
            .filter(|line| !line.is_empty())
            .map(|line| decode("/export", line))
            .collect()
    }
}
