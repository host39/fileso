//! Links that work without an `Authorization` header, because a browser cannot send one when it
//! saves a file or plays a video. A ticket opens one address for reading and nothing else.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use tokio::time::Instant;
use uuid::Uuid;

/// Long enough to pause a large download and go on later.
const LIFETIME: Duration = Duration::from_secs(12 * 60 * 60);
const PARAMETER: &str = "&ticket=";

/// Tickets in memory. A restart ends them all.
#[derive(Clone, Default)]
pub struct Tickets(Arc<Mutex<HashMap<String, Ticket>>>);

struct Ticket {
    /// The path and query it opens.
    address: String,
    /// The session or access token of who asked for it. It is checked again on every use, so
    /// signing out ends the ticket too.
    token: String,
    expires: Instant,
}

impl Tickets {
    /// `address`, which must have a query, with a ticket that opens it for whoever `token`
    /// belongs to.
    pub fn issue(&self, address: &str, token: &str) -> String {
        let id = Uuid::new_v4().simple().to_string();
        let link = format!("{address}{PARAMETER}{id}");
        let now = Instant::now();
        let ticket = Ticket {
            address: address.to_owned(),
            token: token.to_owned(),
            expires: now + LIFETIME,
        };
        let mut tickets = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        tickets.retain(|_, ticket| ticket.expires > now);
        tickets.insert(id, ticket);
        link
    }

    /// The token behind a link from [`Tickets::issue`].
    pub(crate) fn token(&self, link: &str) -> Option<String> {
        let (address, id) = link.rsplit_once(PARAMETER)?;
        let tickets = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let ticket = tickets.get(id)?;
        (ticket.address == address && ticket.expires > Instant::now()).then(|| ticket.token.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test(start_paused = true)]
    async fn a_ticket_opens_its_own_address_until_it_expires() {
        let tickets = Tickets::default();
        let link = tickets.issue("/a?path=x", "secret");
        assert_eq!(tickets.token(&link).as_deref(), Some("secret"));
        assert_eq!(tickets.token(&link.replace("path=x", "path=y")), None);
        assert_eq!(tickets.token(&format!("{link}0")), None);
        assert_eq!(tickets.token("/a?path=x"), None);

        tokio::time::advance(LIFETIME).await;
        assert_eq!(tickets.token(&link), None);
        tickets.issue("/b?path=x", "secret");
        assert_eq!(tickets.0.lock().expect("lock").len(), 1);
    }
}
