//! Lazily reading a repository's `.mailmap`.
//!
//! Opening a repository should not spend a request on a file most pages never
//! consult: the README and tree views, for example, show no contact at all. The
//! map is therefore loaded on the first [`LazyMailmap::get`] — the point at
//! which a view is actually about to format a name or email — and then shared
//! for the rest of the session.

use crate::cache::CachingRepo;
use crate::console_log;
use gib::file_system::Completion;
use gib::object::{Tree, TreeEntryType};
use gib_mailmap::Mailmap;
use std::cell::RefCell;
use std::rc::Rc;

/// A `.mailmap` that is read the first time a view needs to map a contact.
#[derive(Clone)]
pub(crate) struct LazyMailmap {
    repo: Rc<CachingRepo>,
    root_tree: Rc<Tree>,
    loaded: Rc<RefCell<Option<Rc<Mailmap>>>>,
    /// The load under way, so several views asking at once share it.
    in_flight: Rc<RefCell<Option<Completion>>>,
}

impl LazyMailmap {
    pub(crate) fn new(repo: Rc<CachingRepo>, root_tree: Rc<Tree>) -> Self {
        Self {
            repo,
            root_tree,
            loaded: Rc::new(RefCell::new(None)),
            in_flight: Rc::new(RefCell::new(None)),
        }
    }

    /// The parsed map, loading `HEAD:.mailmap` once if this is the first
    /// caller. A missing, unreadable or non-file `.mailmap` yields the empty
    /// map, which leaves every contact as it is.
    pub(crate) async fn get(&self) -> Rc<Mailmap> {
        loop {
            if let Some(map) = self.loaded.borrow().as_ref().cloned() {
                return map;
            }
            let pending = self.in_flight.borrow().as_ref().cloned();
            match pending {
                Some(done) => done.wait().await,
                None => break,
            }
        }

        let done = Completion::new();
        *self.in_flight.borrow_mut() = Some(done.clone());
        let _guard = LoadGuard {
            in_flight: self.in_flight.clone(),
            done,
        };

        let map = Rc::new(read_mailmap(&self.root_tree, &self.repo).await);
        *self.loaded.borrow_mut() = Some(map.clone());
        map
    }
}

/// Clears the in-flight marker however the load ends, including cancellation
/// or a panic, and wakes anyone waiting on it.
struct LoadGuard {
    in_flight: Rc<RefCell<Option<Completion>>>,
    done: Completion,
}

impl Drop for LoadGuard {
    fn drop(&mut self) {
        *self.in_flight.borrow_mut() = None;
        self.done.complete();
    }
}

/// Read `HEAD:.mailmap`
async fn read_mailmap(root_tree: &Tree, repo: &CachingRepo) -> Mailmap {
    let Some(entry) = root_tree
        .entries()
        .find(|e| e.name() == gib_mailmap::MAILMAP.as_bytes())
    else {
        return Mailmap::default();
    };
    if !matches!(
        entry.entry_type(),
        TreeEntryType::File | TreeEntryType::Executable
    ) {
        return Mailmap::default();
    }
    match repo.lookup_object(entry.id()).await {
        Ok(object) => match object.blob() {
            Ok(blob) => Mailmap::parse(blob.data()),
            Err(_) => Mailmap::default(),
        },
        Err(e) => {
            console_log(&format!("webgit: could not read .mailmap: {e:?}"));
            Mailmap::default()
        }
    }
}
