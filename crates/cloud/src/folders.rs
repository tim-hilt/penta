//! The one ordered list of Sync folders (ADR-0020): what every client Syncs,
//! where it sits locally and in the cloud, and who hears about its changes.
//! Adding a Context is one entry here plus its merge hook.

use crate::merge::{
    BookStates, BookmarkStates, Bookmarks, Books, ColorsFile, Drawings, Filters, Merge, Notes,
    TagsFile, Tasks, Themes,
};
use crate::storage::Storage;
use std::sync::Arc;

/// A list a client refreshes when Sync changes files.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Context {
    Drawings,
    Books,
    Bookmarks,
    Tasks,
    Notes,
    Themes,
}

/// One folder Sync keeps equal on this Device and in the cloud.
pub struct Folder {
    /// The `penta/<name>` folder on the Cloud Provider. Folders may share one:
    /// Books and their state.
    pub cloud: &'static str,
    /// Where the files sit, relative to the client's local root.
    pub local: &'static str,
    /// The name of what Sync remembers of it, relative to the state root.
    /// Kept stable: renaming it makes the next Sync transfer everything.
    pub state: &'static str,
    pub merge: fn() -> Arc<dyn Merge>,
    /// The Contexts that hear about changes to its files.
    pub tells: &'static [Context],
}

/// Every Sync folder, in the order a step Syncs them: the files before their
/// state, so that a state seldom arrives before its Item.
pub const FOLDERS: [Folder; 11] = [
    Folder {
        cloud: Drawings::FOLDER,
        local: "Drawings",
        state: Drawings::FOLDER,
        merge: || Arc::new(Drawings),
        tells: &[Context::Drawings],
    },
    Folder {
        cloud: Books::FOLDER,
        local: "Books",
        state: Books::FOLDER,
        merge: || Arc::new(Books),
        tells: &[Context::Books],
    },
    Folder {
        cloud: Books::FOLDER,
        local: "Books/.state",
        state: "BooksState",
        merge: || Arc::new(BookStates),
        tells: &[Context::Books],
    },
    Folder {
        cloud: Bookmarks::FOLDER,
        local: "Bookmarks",
        state: Bookmarks::FOLDER,
        merge: || Arc::new(Bookmarks),
        tells: &[Context::Bookmarks],
    },
    Folder {
        cloud: Bookmarks::FOLDER,
        local: "Bookmarks/.state",
        state: "BookmarksState",
        merge: || Arc::new(BookmarkStates),
        tells: &[Context::Bookmarks],
    },
    Folder {
        cloud: Tasks::FOLDER,
        local: "Tasks",
        state: Tasks::FOLDER,
        merge: || Arc::new(Tasks),
        tells: &[Context::Tasks],
    },
    Folder {
        cloud: Notes::FOLDER,
        local: "Notes",
        state: Notes::FOLDER,
        merge: || Arc::new(Notes),
        tells: &[Context::Notes],
    },
    // The Tags and Filters show in the Tasks.
    Folder {
        cloud: TagsFile::FOLDER,
        local: "Tags",
        state: TagsFile::FOLDER,
        merge: || Arc::new(TagsFile),
        tells: &[Context::Tasks],
    },
    // The Highlight Colors show in the Books and the Bookmarks (ADR-0034).
    Folder {
        cloud: ColorsFile::FOLDER,
        local: "Colors",
        state: ColorsFile::FOLDER,
        merge: || Arc::new(ColorsFile),
        tells: &[Context::Books, Context::Bookmarks],
    },
    Folder {
        cloud: Filters::FOLDER,
        local: "Filters",
        state: Filters::FOLDER,
        merge: || Arc::new(Filters),
        tells: &[Context::Tasks],
    },
    Folder {
        cloud: Themes::FOLDER,
        local: "Themes",
        state: Themes::FOLDER,
        merge: || Arc::new(Themes),
        tells: &[Context::Themes],
    },
];

/// Every cloud folder once, in order: what Connect makes sure exists.
pub fn cloud_folders() -> impl Iterator<Item = &'static str> {
    FOLDERS
        .iter()
        .enumerate()
        .filter(|(i, folder)| FOLDERS[..*i].iter().all(|f| f.cloud != folder.cloud))
        .map(|(_, folder)| folder.cloud)
}

/// The storage of each Sync folder, in `FOLDERS` order: the one list both
/// starting and Reconnecting take them from. `open` opens the cloud folder
/// named; folders that share one share its storage.
pub fn open_storages<E>(
    open: impl Fn(&str) -> Result<Arc<dyn Storage>, E>,
) -> Result<Vec<Arc<dyn Storage>>, E> {
    let mut opened: Vec<(&str, Arc<dyn Storage>)> = Vec::new();
    for cloud in cloud_folders() {
        opened.push((cloud, open(cloud)?));
    }
    Ok(FOLDERS
        .iter()
        .filter_map(|folder| {
            let (_, storage) = opened.iter().find(|(cloud, _)| *cloud == folder.cloud)?;
            Some(Arc::clone(storage))
        })
        .collect())
}

/// The Contexts that hear about changes to the files of cloud folder `cloud`.
pub fn tells(cloud: &str) -> &'static [Context] {
    FOLDERS
        .iter()
        .find(|folder| folder.cloud == cloud)
        .map_or(&[], |folder| folder.tells)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_every_folder_in_todays_order_with_todays_state_names() {
        let listed: Vec<_> = FOLDERS.iter().map(|f| (f.local, f.state)).collect();
        assert_eq!(
            listed,
            [
                ("Drawings", "Drawings"),
                ("Books", "Books"),
                ("Books/.state", "BooksState"),
                ("Bookmarks", "Bookmarks"),
                ("Bookmarks/.state", "BookmarksState"),
                ("Tasks", "Tasks"),
                ("Notes", "Notes"),
                ("Tags", "Tags"),
                ("Colors", "Colors"),
                ("Filters", "Filters"),
                ("Themes", "Themes"),
            ]
        );
    }

    #[test]
    fn state_names_are_unique_and_folders_share_a_cloud_folder_on_purpose() {
        for (i, a) in FOLDERS.iter().enumerate() {
            for b in &FOLDERS[..i] {
                assert_ne!(a.state, b.state);
                assert_ne!(a.local, b.local);
                if a.cloud == b.cloud {
                    assert_eq!(a.tells, b.tells, "{} shared by two Contexts", a.cloud);
                    assert!(a.local.starts_with(b.local), "only a state shares");
                }
            }
        }
    }

    #[test]
    fn connect_covers_every_cloud_folder_once() {
        let connected: Vec<_> = cloud_folders().collect();
        assert_eq!(connected.len(), 9);
        assert!(FOLDERS.iter().all(|f| connected.contains(&f.cloud)));
    }

    #[test]
    fn colors_tell_the_books_and_the_bookmarks() {
        assert_eq!(
            tells(ColorsFile::FOLDER),
            [Context::Books, Context::Bookmarks]
        );
        assert_eq!(tells(TagsFile::FOLDER), [Context::Tasks]);
        assert_eq!(tells("Unknown"), []);
    }
}
