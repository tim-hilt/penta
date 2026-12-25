//! What a store reads from the files of a folder, kept until they change, so
//! that asking again costs one listing of the folder.

use crate::files::{Files, Stamp};
use std::collections::HashMap;
use std::io;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

/// The files `<stem><extension>` directly in a folder, each read as an `Item`,
/// and the `View` made of all of them. A file is read again only once its stamp
/// changed, whoever changed it, and the View is made again only once some file
/// was added, changed or removed.
#[derive(Debug)]
pub struct FolderCache<Item, View> {
    files: Arc<dyn Files>,
    folder: PathBuf,
    extension: &'static str,
    item_of: fn(stem: &str, text: &str) -> Option<Item>,
    view_of: fn(Vec<Arc<Item>>) -> View,
    kept: Mutex<Kept<Item, View>>,
}

#[derive(Debug)]
struct Kept<Item, View> {
    /// By file name; the Item is `None` for a file that is none.
    items: HashMap<String, (Stamp, Option<Arc<Item>>)>,
    /// The View of `items`; `None` before the first is made.
    view: Option<Arc<View>>,
}

impl<Item, View> FolderCache<Item, View> {
    /// Reads nothing yet. `extension` has its dot. `item_of` gets a file's name
    /// without the extension and its text, and gives `None` for a file that is
    /// no Item; `view_of` gets the Items in no order.
    pub fn new(
        files: Arc<dyn Files>,
        folder: PathBuf,
        extension: &'static str,
        item_of: fn(stem: &str, text: &str) -> Option<Item>,
        view_of: fn(Vec<Arc<Item>>) -> View,
    ) -> Self {
        Self {
            files,
            folder,
            extension,
            item_of,
            view_of,
            kept: Mutex::new(Kept {
                items: HashMap::new(),
                view: None,
            }),
        }
    }

    /// The View of the files as they are now. A file that can't be read is left
    /// out, and tried again the next time.
    pub fn view(&self) -> io::Result<Arc<View>> {
        let listed = self.files.list(&self.folder)?;
        let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        let mut before = std::mem::take(&mut kept.items);
        let mut changed = false;
        for file in listed {
            let Some(stem) = file.name.strip_suffix(self.extension) else {
                continue;
            };
            let item = match before.remove(&file.name) {
                Some((stamp, item)) if stamp == file.stamp => item,
                _ => {
                    changed = true;
                    let Ok(text) = self.files.read(&self.folder.join(&file.name)) else {
                        continue;
                    };
                    (self.item_of)(stem, &text).map(Arc::new)
                }
            };
            kept.items.insert(file.name, (file.stamp, item));
        }
        // What is left of `before` is no longer in the folder.
        if let Some(view) = &kept.view
            && !changed
            && before.is_empty()
        {
            return Ok(view.clone());
        }
        let items = kept.items.values().filter_map(|(_, item)| item.clone());
        let view = Arc::new((self.view_of)(items.collect()));
        kept.view = Some(view.clone());
        Ok(view)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::MemoryFiles;
    use std::path::Path;

    /// The words of the `.md` files in `F`, sorted; "-" is no Item.
    fn words(files: &Arc<MemoryFiles>) -> FolderCache<String, Vec<String>> {
        FolderCache::new(
            files.clone(),
            "F".into(),
            ".md",
            |stem, text| (text != "-").then(|| format!("{stem}:{text}")),
            |items| {
                let mut words: Vec<_> = items.iter().map(|i| i.to_string()).collect();
                words.sort();
                words
            },
        )
    }

    fn write(files: &MemoryFiles, name: &str, text: &str) {
        files.write(&Path::new("F").join(name), text).unwrap();
    }

    #[test]
    fn the_view_follows_files_added_changed_and_removed() {
        let files = Arc::new(MemoryFiles::default());
        let cache = words(&files);
        assert!(cache.view().unwrap().is_empty());
        write(&files, "a.md", "one");
        write(&files, "b.md", "two");
        write(&files, "c.md", "-");
        write(&files, "d.png", "three");
        assert_eq!(*cache.view().unwrap(), ["a:one", "b:two"]);
        write(&files, "a.md", "six");
        assert_eq!(*cache.view().unwrap(), ["a:six", "b:two"]);
        files.remove(Path::new("F/a.md")).unwrap();
        assert_eq!(*cache.view().unwrap(), ["b:two"]);
    }

    #[test]
    fn unchanged_files_give_the_same_view_without_making_it_again() {
        let files = Arc::new(MemoryFiles::default());
        write(&files, "a.md", "one");
        let cache = words(&files);
        let first = cache.view().unwrap();
        assert!(Arc::ptr_eq(&first, &cache.view().unwrap()));
        write(&files, "a.md", "one");
        assert!(!Arc::ptr_eq(&first, &cache.view().unwrap()));
    }

    #[test]
    fn an_unreadable_file_is_left_out_and_tried_again() {
        let files = Arc::new(MemoryFiles::default());
        let path = Path::new("F/a.md");
        files.write_bytes(path, b"\xff").unwrap();
        let cache = words(&files);
        assert!(cache.view().unwrap().is_empty());
        let empty = cache.view().unwrap();
        assert!(!Arc::ptr_eq(&empty, &cache.view().unwrap()));
        files.write(path, "one").unwrap();
        assert_eq!(*cache.view().unwrap(), ["a:one"]);
    }
}
