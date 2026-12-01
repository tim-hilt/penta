import { showCanvas } from "./drawings/CanvasView";
import { CloudBacking } from "./cloud/CloudBacking";
import { Appearance } from "./settings/Appearance";
import { ThemeSetting } from "./settings/ThemeSetting";
import { ThemeStore } from "./settings/ThemeStore";
import { applyChromeColors } from "./drawings/chrome/ChromeColors";
import { SettingsView } from "./settings/SettingsView";
import { DrawingSettings } from "./drawings/chrome/DrawingSettings";
import { copyInBrowser, DrawingExport, downloadInBrowser } from "./drawings/export/DrawingExport";
import { exportPng } from "./drawings/export/PngExport";
import type { Core } from "./core/Core";
import { DrawingStore } from "./drawings/gallery/DrawingStore";
import { Gallery } from "./drawings/gallery/Gallery";
import { GalleryView } from "./drawings/gallery/GalleryView";
import type { OpenDrawing } from "./drawings/gallery/OpenDrawing";
import { ThumbnailRenderer } from "./drawings/gallery/ThumbnailRenderer";
import { Thumbnails } from "./drawings/gallery/Thumbnails";
import type { FileStorage } from "./storage/FileStorage";
import { requestPersistenceOnFirstCall } from "./storage/PersistentStorage";
import type { Excalifont } from "./drawings/text/Excalifont";
import { browserHistory } from "./navigation/browserHistory";
import { Navigation } from "./navigation/Navigation";
import { BookmarkFiles } from "./bookmarks/BookmarkFiles";
import { BookmarksModel } from "./bookmarks/BookmarksModel";
import { listenForHandedPages } from "./bookmarks/Bookmarklet";
import { BookmarksView } from "./bookmarks/BookmarksView";
import { PageDownloader } from "./bookmarks/PageDownloader";
import { NoteFiles } from "./notes/NoteFiles";
import { NotesModel } from "./notes/NotesModel";
import { NotesView } from "./notes/NotesView";
import { readClipboardIfAllowed } from "./commandmenu/Clipboard";
import { CommandMenuModel } from "./commandmenu/CommandMenuModel";
import { CommandMenuView } from "./commandmenu/CommandMenuView";
import { RecentItems } from "./commandmenu/RecentItems";
import { Confirmation } from "./commandmenu/Confirmation";
import { Shell } from "./shell/Shell";
import { TaskFiles } from "./tasks/TaskFiles";
import { TasksModel } from "./tasks/TasksModel";
import { TasksSidebar } from "./tasks/TasksSidebar";
import { TasksView } from "./tasks/TasksView";

/**
 * The app: the shell with its five Contexts; the Tasks and Bookmarks in their panes, and in
 * Drawings the Gallery, from which a Drawing is opened into the Canvas, and
 * back. Drawings are kept saved as they change (autosave), and when the page
 * goes to the background.
 */
export async function startApp(
  root: HTMLElement,
  device: GPUDevice,
  core: Core,
  font: Excalifont,
  storage: FileStorage,
): Promise<void> {
  const store = new DrawingStore(storage, core, requestPersistenceOnFirstCall(navigator.storage));
  const thumbnails = new Thumbnails(store, new ThumbnailRenderer(device, core, font));
  const gallery = await Gallery.start(store, core, thumbnails);

  // Cloud Backing Syncs while the tab is shown and online; the Gallery lists again what a step changed.
  const cloud = await CloudBacking.open(core, storage, (url, init) => fetch(url, init), store);
  cloud.setVisible(document.visibilityState === "visible");
  cloud.setOnline(navigator.onLine);
  store.onLocalChange = () => cloud.localChange();
  cloud.onSynced((names) => {
    // The open Drawing takes what Sync did to it before the Gallery lists again.
    void (gallery.open?.syncDidChange(names) ?? Promise.resolve()).then(() => gallery.reload());
  });
  document.addEventListener("visibilitychange", () =>
    cloud.setVisible(document.visibilityState === "visible"),
  );
  addEventListener("online", () => cloud.setOnline(true));
  addEventListener("offline", () => cloud.setOnline(false));
  const settings = new DrawingSettings(localStorage);
  const appearance = new Appearance(localStorage, matchMedia("(prefers-color-scheme: dark)"));
  // The Custom Themes Sync; which Theme is chosen stays on this Device.
  const themes = await ThemeStore.open(storage);
  themes.onSaved = () => cloud.themesSaved();
  cloud.onThemesChanged(() => void themes.reload());
  const themeSetting = new ThemeSetting(localStorage, themes);
  const showChromeColors = () =>
    applyChromeColors(document.documentElement, appearance.isDark, themeSetting.theme);
  themeSetting.subscribe(showChromeColors);
  showChromeColors();

  const navigation = new Navigation(browserHistory(window), localStorage);
  const taskFiles = await TaskFiles.open(storage);
  const tasks = new TasksModel(taskFiles);
  const shell = new Shell(
    navigation,
    new SettingsView(navigation, appearance, themeSetting, cloud, tasks),
  );
  root.replaceChildren(shell.element);
  tasks.onSaved = () => cloud.tasksSaved();
  cloud.onTasksChanged(() => void tasks.syncDidChange());
  const tasksView = new TasksView(tasks, {
    open: (id) => navigation.openItem(id),
    back: () => navigation.back(),
    close: () => navigation.closeItem(),
  });
  shell.pane("tasks").append(tasksView.element);
  const sidebar = new TasksSidebar(tasks, navigation, shell.section("tasks"));
  // A list the user opens gets its own History entry and address.
  const listShown = tasks.onChange;
  tasks.onChange = () => {
    listShown();
    sidebar.update();
    if (!tasks.editing) navigation.showList(tasks.list);
  };
  const noteFiles = await NoteFiles.open(storage);
  const notes = new NotesModel(noteFiles, () => tasks.allTags);
  noteFiles.onSaved = () => cloud.notesSaved();
  noteFiles.onTagsSaved = () => void tasks.syncDidChange();
  cloud.onNotesChanged(() => void notes.syncDidChange());
  shell.pane("notes").append(new NotesView(notes).element);
  const bookmarkFiles = await BookmarkFiles.open(storage);
  const bookmarks = new BookmarksModel(bookmarkFiles, new PageDownloader(), () => tasks.allTags);
  bookmarkFiles.onSaved = () => cloud.bookmarksSaved();
  cloud.onBookmarksChanged(() => void bookmarks.syncDidChange());
  // The Tags file is shared: Tags a Bookmark added are known to the Tasks, and a Tag Deleted there leaves the Bookmarks.
  bookmarkFiles.onTagsSaved = () => void tasks.syncDidChange();
  tasks.onTagDeleted = (tag) => {
    notes.removeTagEverywhere(tag);
    bookmarks.removeTagEverywhere(tag);
  };
  const bookmarksView = new BookmarksView(bookmarks, {
    openDetails: (id) => navigation.openItem(id),
    closeDetails: () => navigation.closeItem(),
    immersive: (on) => shell.setFocused(on),
  });
  shell.pane("bookmarks").append(bookmarksView.element);
  // The bookmarklet hands over the page of a browser tab, to Save as the user sees it.
  listenForHandedPages(window, (page) => {
    navigation.select("bookmarks");
    bookmarksView.save(page);
  });
  const pane = shell.pane("drawings");

  // ⌘K / Ctrl-K: find any Item and run any Command; opening an Item goes the way a link to it does.
  // Every Item opened, from wherever, is listed by its empty field.
  const recent = new RecentItems(localStorage);
  notes.onOpened = (id) => recent.record({ context: "notes", id });
  const confirmation = new Confirmation();
  const commandMenu = new CommandMenuModel(
    {
      stores: () => ({
        tasks: taskFiles.store,
        notes: noteFiles.store,
        bookmarks: bookmarkFiles.store,
      }),
      drawings: () =>
        gallery.drawings.map((d) => ({
          id: d.id,
          name: d.name,
          changed: new Date(d.modified).toISOString(),
        })),
      context: () => (navigation.selected === "books" ? "tasks" : navigation.selected),
      look: () => ({
        themes: themes.all.map(({ id, name }) => ({ id, name })),
        theme: themeSetting.chosen.id,
        appearance: appearance.choice,
      }),
      clipboard: readClipboardIfAllowed,
      recent: () => recent.items(),
    },
    {
      openItem: (context, id, match) => {
        navigation.select(context);
        if (context === "notes") notes.open(id, match);
        else navigation.openItem(id);
      },
      addTask: ({ title, priority, tags }) => tasks.add(title, { priority, tags }),
      openNewTaskSheet: () => {
        navigation.select("tasks");
        tasksView.openNewTask();
      },
      newNote: (title) => {
        navigation.select("notes");
        notes.add(title);
      },
      newDrawing: (name) => {
        navigation.select("drawings");
        void gallery.createDrawing(name);
      },
      saveBookmark: async (address) => {
        const saved = await bookmarks.saveAddress(address);
        if (saved.kind === "invalid") return confirmation.show("Not a web address");
        // One Saved already is opened, as Save does.
        if (saved.kind === "existing") {
          navigation.select("bookmarks");
          navigation.openItem(saved.bookmark.id);
        } else confirmation.show("Bookmark saved");
      },
      goTo: (context) => navigation.select(context),
      openSettings: () => navigation.openSettings(),
      openFilter: (id) => navigation.selectList({ kind: "filter", id }),
      previewLook: (look) => {
        themeSetting.preview(look?.kind === "theme" ? (themes.find(look.id) ?? null) : null);
        appearance.preview(look?.kind === "appearance" ? look.choice : null);
      },
      keepLook: (look) => {
        themeSetting.preview(null);
        appearance.preview(null);
        if (look.kind === "appearance") appearance.choice = look.choice;
        else {
          const theme = themes.find(look.id);
          if (theme) themeSetting.theme = theme;
        }
      },
      confirm: (message) => confirmation.show(message),
    },
  );
  new CommandMenuView(commandMenu, tasks);
  shell.openCommandMenu = () => commandMenu.open();

  let canvas: { drawing: OpenDrawing; stop: () => void } | undefined;
  let galleryView: GalleryView | undefined;

  const show = () => {
    const drawing = gallery.open;
    if (canvas && canvas.drawing !== drawing) {
      canvas.stop();
      canvas = undefined;
      // Gone without the address asking (deleted by Sync): its address goes too.
      if (!drawing) navigation.closeItem();
    }
    shell.setFocused(drawing !== undefined);
    // An opened Drawing (from the Gallery) gets its address.
    if (drawing && gallery.openId) navigation.openItem(gallery.openId);
    if (drawing) {
      galleryView?.dispose();
      galleryView = undefined;
      if (!canvas) {
        const shown = showCanvas(pane, device, drawing.editor, font, {
          edited: () => drawing.editorDidChange(),
          back: () => navigation.closeItem(),
          settings,
          appearance,
          export: new DrawingExport(drawing, {
            save: downloadInBrowser,
            copy: copyInBrowser,
            png: (scope) => exportPng(device, font, drawing.editor, scope),
          }),
        });
        drawing.onMerged = shown.refresh;
        canvas = { drawing, stop: shown.stop };
      }
    } else {
      if (!galleryView) {
        galleryView = new GalleryView(gallery, () => appearance.isDark, cloud);
        pane.replaceChildren(galleryView.element);
      }
      galleryView.update();
    }
  };
  // The Gallery's thumbnails are of the Canvas in the appearance shown.
  appearance.subscribe(() => {
    showChromeColors();
    galleryView?.appearanceChanged();
  });
  gallery.onChange = show;
  // The address decides what is open: no Item (or another Context) is the Gallery, the
  // Tasks list and the Bookmarks list, and an Item ID the Device does not have is dropped from the address.
  const followAddress = () => {
    shell.update();
    sidebar.update();
    const { selected, item } = navigation;
    const task = selected === "tasks" ? item : undefined;
    const drawing = selected === "drawings" ? item : undefined;
    const bookmark = selected === "bookmarks" ? item : undefined;
    bookmarks.openLinked(bookmark);
    // A Bookmark the Device does not have is dropped from the address.
    if (bookmark !== undefined && !bookmarks.bookmark(bookmark)) return navigation.closeItem();
    // The Title on top is empty: the address is put back, whatever the browser went to.
    const held = selected === "tasks" && tasks.isLeavingBlocked ? tasks.editing?.id : undefined;
    if (held !== undefined && held !== task) return navigation.openItem(held);
    tasks.openLinked(task);
    if (task !== undefined && !tasks.editing) return navigation.closeItem();
    if (selected === "tasks" && task === undefined && !navigation.settings) {
      // The address names the list; one that names none (or a Filter that is gone) gets the list shown.
      const named = navigation.list;
      const known = named?.kind === "filters" || tasks.filters.some((f) => f.id === named?.id);
      if (named && known) tasks.list = named;
      else navigation.settleList(tasks.list);
    }
    if (drawing === undefined) void gallery.close();
    else if (gallery.openId === drawing) return;
    else if (gallery.drawings.some((entry) => entry.id === drawing))
      void gallery.openDrawing(drawing);
    else navigation.closeItem();
  };
  // What the address opens, once it is settled (an Item that is not there is closed by then).
  const follow = () => {
    followAddress();
    const { selected, item } = navigation;
    if (item !== undefined && selected !== "books") recent.record({ context: selected, id: item });
  };
  navigation.onChange = follow;
  follow();
  show();

  // The page may be gone before the delay of an autosave is over.
  // So may a pending Close of a Task, which is committed too.
  const background = () => {
    void gallery.open?.saveNow();
    tasks.commit();
  };
  document.addEventListener("visibilitychange", () => {
    if (document.visibilityState === "hidden") background();
  });
  addEventListener("pagehide", background);
}
