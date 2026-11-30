//! The session collection: which sessions exist, which one is active, and the
//! order the sidebar shows them in.
//!
//! This layer is deliberately free of GPUI so ordering, grouping, filtering
//! and the create/pin/rename/duplicate/delete transitions can be tested
//! without a window. Views own composers, focus and dialogs; the store owns
//! the data.
use super::{Recency, Session, SessionId, SessionIds};
use std::time::SystemTime;

/// One band of the session list: the pinned sessions, or one recency group.
#[derive(Debug, PartialEq, Eq)]
pub struct SessionGroup {
    pub title: &'static str,
    pub rows: Vec<SessionId>,
}

#[derive(Default)]
pub struct SessionStore {
    sessions: Vec<Session>,
    ids: SessionIds,
    active: usize,
}

impl SessionStore {
    pub fn new(sessions: Vec<Session>, ids: SessionIds) -> Self {
        Self {
            sessions,
            ids,
            active: 0,
        }
    }

    pub(super) fn last_id(&self) -> u64 {
        self.ids.0
    }

    pub fn is_empty(&self) -> bool {
        self.sessions.is_empty()
    }

    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.sessions.len()
    }

    pub fn all(&self) -> &[Session] {
        &self.sessions
    }

    pub fn get(&self, index: usize) -> Option<&Session> {
        self.sessions.get(index)
    }

    pub fn get_mut(&mut self, index: usize) -> Option<&mut Session> {
        self.sessions.get_mut(index)
    }

    pub fn by_id(&self, id: SessionId) -> Option<&Session> {
        self.index_of(id).map(|index| &self.sessions[index])
    }

    pub fn by_id_mut(&mut self, id: SessionId) -> Option<&mut Session> {
        let index = self.index_of(id)?;
        Some(&mut self.sessions[index])
    }

    pub fn index_of(&self, id: SessionId) -> Option<usize> {
        self.sessions.iter().position(|session| session.id == id)
    }

    pub fn active_index(&self) -> usize {
        self.active
    }

    pub fn active(&self) -> Option<&Session> {
        self.sessions.get(self.active)
    }

    pub fn active_mut(&mut self) -> Option<&mut Session> {
        self.sessions.get_mut(self.active)
    }

    pub fn active_id(&self) -> Option<SessionId> {
        self.active().map(|session| session.id)
    }

    /// Makes `index` active when it exists, and reports whether it did.
    pub fn set_active(&mut self, index: usize) -> bool {
        if index >= self.sessions.len() {
            return false;
        }
        self.active = index;
        true
    }

    /// The number of sessions a person started here, for the next untitled
    /// name.
    pub fn untitled_count(&self) -> usize {
        self.sessions
            .iter()
            .filter(|session| !session.show_opening)
            .count()
    }

    /// Adds an empty session and returns its identity and index.
    pub fn create(&mut self, title: String) -> (SessionId, usize) {
        let id = self.ids.allocate();
        self.sessions.push(Session::empty(id, title));
        (id, self.sessions.len() - 1)
    }

    /// Copies `id`'s conversation and evidence into a new session.
    pub fn duplicate(&mut self, id: SessionId) -> Option<(SessionId, usize)> {
        let index = self.index_of(id)?;
        let copy = self.sessions[index].duplicate(self.ids.allocate());
        let id = copy.id;
        self.sessions.push(copy);
        Some((id, self.sessions.len() - 1))
    }

    /// Removes a session and returns the index it occupied.
    pub fn remove(&mut self, id: SessionId) -> Option<usize> {
        let index = self.index_of(id)?;
        self.sessions.remove(index);
        self.active = self.active.min(self.sessions.len().saturating_sub(1));
        Some(index)
    }

    pub fn toggle_pin(&mut self, id: SessionId) -> Option<bool> {
        let session = self.by_id_mut(id)?;
        session.pinned = !session.pinned;
        Some(session.pinned)
    }

    pub fn rename(&mut self, id: SessionId, title: &str) -> bool {
        self.by_id_mut(id)
            .is_some_and(|session| session.rename(title))
    }

    /// Sessions as the sidebar shows them: pinned first, then by local
    /// calendar day, each band most recently active first. `query` filters by
    /// title, ignoring case; an empty query keeps every session.
    pub fn groups(&self, query: &str, now: SystemTime) -> Vec<SessionGroup> {
        let query = query.trim().to_lowercase();
        let visible =
            |session: &Session| query.is_empty() || session.title.to_lowercase().contains(&query);
        let mut groups: Vec<SessionGroup> = Vec::new();
        let mut push = |title: &'static str, mut rows: Vec<(SystemTime, SessionId)>| {
            if rows.is_empty() {
                return;
            }
            rows.sort_by_key(|(at, _)| std::cmp::Reverse(*at));
            groups.push(SessionGroup {
                title,
                rows: rows.into_iter().map(|(_, id)| id).collect(),
            });
        };
        push(
            "Pinned",
            self.sessions
                .iter()
                .filter(|session| session.pinned && visible(session))
                .map(|session| (session.last_activity, session.id))
                .collect(),
        );
        for recency in Recency::ORDER {
            push(
                recency.title(),
                self.sessions
                    .iter()
                    .filter(|session| {
                        !session.pinned && visible(session) && session.recency(now) == recency
                    })
                    .map(|session| (session.last_activity, session.id))
                    .collect(),
            );
        }
        groups
    }

    /// The sessions the sidebar lists for `query`, in the order it lists them.
    pub fn order(&self, query: &str, now: SystemTime) -> Vec<SessionId> {
        self.groups(query, now)
            .into_iter()
            .flat_map(|group| group.rows)
            .collect()
    }

    /// The session that should take over when `id` is deleted: the next row
    /// the person can see, else the previous one.
    pub fn successor(&self, id: SessionId, query: &str, now: SystemTime) -> Option<SessionId> {
        let order = self.order(query, now);
        let at = order.iter().position(|row| *row == id)?;
        order
            .get(at + 1)
            .or_else(|| at.checked_sub(1).and_then(|before| order.get(before)))
            .copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{Local, TimeZone};

    fn store_with(titles: &[&str]) -> SessionStore {
        let mut store = SessionStore::default();
        for title in titles {
            store.create((*title).to_owned());
        }
        store
    }

    #[test]
    fn pinned_sessions_lead_and_the_rest_group_by_local_day() {
        let local_noon =
            |day| SystemTime::from(Local.with_ymd_and_hms(2026, 2, day, 12, 0, 0).unwrap());
        let now = local_noon(11);
        let mut store = store_with(&["Rollout", "Worker", "Audit"]);
        let ids: Vec<_> = store.all().iter().map(|session| session.id).collect();
        for (id, day) in ids.iter().zip([11, 10, 7]) {
            store.by_id_mut(*id).unwrap().last_activity = local_noon(day);
        }
        store.toggle_pin(ids[2]);

        let groups = store.groups("", now);
        assert_eq!(
            groups
                .iter()
                .map(|group| (group.title, group.rows.len()))
                .collect::<Vec<_>>(),
            vec![("Pinned", 1), ("Today", 1), ("Yesterday", 1)],
            "a pinned session leaves its recency band: {groups:?}"
        );
        assert_eq!(store.order("", now), vec![ids[2], ids[0], ids[1]]);
    }

    #[test]
    fn the_filter_matches_titles_without_case_and_keeps_the_grouping() {
        let now = SystemTime::now();
        let store = store_with(&["Checkout rollout", "Worker restarts"]);
        let ids: Vec<_> = store.all().iter().map(|session| session.id).collect();
        assert_eq!(store.order("ROLL", now), vec![ids[0]]);
        assert!(store.groups("nothing matches", now).is_empty());
    }

    #[test]
    fn deleting_the_active_session_hands_over_to_the_next_visible_row() {
        let now = SystemTime::now();
        let mut store = store_with(&["First", "Second"]);
        let ids: Vec<_> = store.all().iter().map(|session| session.id).collect();
        assert_eq!(store.successor(ids[0], "", now), Some(ids[1]));
        assert_eq!(store.successor(ids[1], "", now), Some(ids[0]));
        store.remove(ids[0]);
        assert_eq!(store.len(), 1);
        assert_eq!(store.active_id(), Some(ids[1]));
    }

    #[test]
    fn a_duplicate_keeps_the_conversation_and_drops_the_pin() {
        let mut store = store_with(&["Rollout"]);
        let original = store.all()[0].id;
        store.toggle_pin(original);
        let (copy, index) = store.duplicate(original).expect("the original exists");
        assert_eq!(index, 1);
        let copy = store.by_id(copy).unwrap();
        assert_eq!(copy.title, "Rollout copy");
        assert!(!copy.pinned, "a copy starts unpinned");
    }

    #[test]
    fn renaming_rejects_a_blank_title() {
        let mut store = store_with(&["Rollout"]);
        let id = store.all()[0].id;
        assert!(!store.rename(id, "   "));
        assert!(store.rename(id, "Checkout rollout"));
        assert_eq!(store.by_id(id).unwrap().title, "Checkout rollout");
    }
}
