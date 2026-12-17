import { showCanvas } from "./drawings/CanvasView";
import { CloudBacking } from "./cloud/CloudBacking";
import { Appearance } from "./settings/Appearance";
import { ThemeSetting } from "./settings/ThemeSetting";
import { ThemeStore } from "./settings/ThemeStore";
import { applyChromeColors } from "./drawings/chrome/ChromeColors";
import { SettingsView } from "./settings/SettingsView";
import { DrawingSettings } from "./drawings/chrome/DrawingSettings";
import {
  copyInBrowser,
  DrawingExport,
  downloadInBrowser,
  saveCopyInBrowser,
} from "./drawings/export/DrawingExport";
import { exportDrawingPng, exportPng } from "./drawings/export/PngExport";
import type { Core } from "./core/Core";
import { DrawingStore } from "./drawings/gallery/DrawingStore";
import { DiskFiles } from "./drawings/gallery/DiskFiles";
import {
  browserFilePicking,
  importPicked,
  IndexedDbHandles,
  openPicked,
  saveAsPicked,
} from "./drawings/gallery/FilePicking";
import { Gallery } from "./drawings/gallery/Gallery";
import { GalleryView } from "./drawings/gallery/GalleryView";
import type { OpenDrawing } from "./drawings/gallery/OpenDrawing";
import { ThumbnailRenderer } from "./drawings/gallery/ThumbnailRenderer";
import { Thumbnails } from "./drawings/gallery/Thumbnails";
import { readDrawing } from "./drawings/imagefile/ImageFile";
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
import { renameInAllContexts } from "./tasks/RenameTag";
import { TaskFiles } from "./tasks/TaskFiles";
import { TasksModel } from "./tasks/TasksModel";
import { TasksSidebar } from "./tasks/TasksSidebar";
import { TasksView } from "./tasks/TasksView";

/**
 * The app: the shell with its five Contexts; the Tasks and Bookmarks in their panes, and in
 * Drawings the Gallery, from which a Drawing is opened into the Canvas, and
 * back. Drawings are kept saved as they change (autosave), and when the page
 * goes to the background.
 *
 * Start is a list of named steps: Cloud Backing, the look, one per Context, the Command Menu,
 * the Drawings pane and routing. A new Context touches its own step, the Command Menu and routing.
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
  const diskFiles = new DiskFiles(store, core, storage, new IndexedDbHandles(), {
    paint: (drawing) => exportDrawingPng(device, font, core, drawing),
  });
  const gallery = await Gallery.start(store, core, thumbnails, { diskFiles });
  const cloud = await startCloudBacking(core, storage, store, gallery);
  const look = await startLook(storage, cloud);

  const navigation = new Navigation(browserHistory(window), localStorage);
  const taskFiles = await TaskFiles.open(storage);
  const tasks = new TasksModel(taskFiles);
  const shell = new Shell(
    navigation,
    new SettingsView(navigation, look.appearance, look.themeSetting, cloud, tasks),
  );
  root.replaceChildren(shell.element);
  const recent = new RecentItems(localStorage);

  const { tasksView, sidebar } = startTasks(shell, navigation, tasks, cloud);
  const { noteFiles, notes } = await startNotes(storage, shell, tasks, cloud, recent);
  const { bookmarkFiles, bookmarks } = await startBookmarks(
    storage,
    shell,
    navigation,
    tasks,
    cloud,
  );
  // The Tags file is shared: a Tag Deleted in the Tasks leaves the Notes and Bookmarks.
  tasks.onTagDeleted = (tag) => {
    notes.removeTagEverywhere(tag);
    bookmarks.removeTagEverywhere(tag);
  };

  tasks.renameTagEverywhere = renameInAllContexts(notes, bookmarks);

  startCommandMenu({
    core,
    device,
    font,
    shell,
    navigation,
    gallery,
    look,
    recent,
    tasks,
    tasksView,
    notes,
    bookmarks,
    stores: () => ({
      tasks: taskFiles.store,
      notes: noteFiles.store,
      bookmarks: bookmarkFiles.store,
    }),
  });
  const showDrawings = startDrawings({
    core,
    device,
    font,
    shell,
    navigation,
    gallery,
    look,
    cloud,
  });
  followAddresses({ shell, navigation, sidebar, tasks, bookmarks, gallery, recent });
  showDrawings();

  // The page may be gone before the delay of an autosave is over.
  // So may a pending Close of a Task, which is committed too.
  const background = () => {
    void gallery.open?.saveNow();
    tasks.commit();
  };
  // A Disk File edited elsewhere is taken in when the page is back in front.
  const front = () => void gallery.open?.cameToFront();
  document.addEventListener("visibilitychange", () => {
    if (document.visibilityState === "hidden") background();
    else front();
  });
  addEventListener("focus", front);
  addEventListener("pagehide", background);
}

/** Cloud Backing Syncs while the tab is shown and online; the Gallery lists again what a step changed. */
async function startCloudBacking(
  core: Core,
  storage: FileStorage,
  store: DrawingStore,
  gallery: Gallery,
): Promise<CloudBacking> {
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
  return cloud;
}

/** What the user chose to see: Drawing settings, light/dark, and the Themes (the Custom ones Sync). */
interface Look {
  settings: DrawingSettings;
  appearance: Appearance;
  themes: ThemeStore;
  themeSetting: ThemeSetting;
  showChromeColors: () => void;
}

async function startLook(storage: FileStorage, cloud: CloudBacking): Promise<Look> {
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
  return { settings, appearance, themes, themeSetting, showChromeColors };
}

function startTasks(shell: Shell, navigation: Navigation, tasks: TasksModel, cloud: CloudBacking) {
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
  // `due` Queries and the rows' dates depend on the day. A timer may sleep past midnight, so also
  // check when the page comes back to front.
  const atMidnight = () => {
    const now = new Date();
    const midnight = new Date(now.getFullYear(), now.getMonth(), now.getDate() + 1);
    setTimeout(() => {
      tasks.dayMayHaveChanged();
      atMidnight();
    }, midnight.getTime() - now.getTime());
  };
  atMidnight();
  document.addEventListener("visibilitychange", () => {
    if (document.visibilityState === "visible") tasks.dayMayHaveChanged();
  });
  return { tasksView, sidebar };
}

async function startNotes(
  storage: FileStorage,
  shell: Shell,
  tasks: TasksModel,
  cloud: CloudBacking,
  recent: RecentItems,
) {
  const noteFiles = await NoteFiles.open(storage);
  const notes = new NotesModel(noteFiles, () => tasks.allTags);
  noteFiles.onSaved = () => cloud.notesSaved();
  noteFiles.onTagsSaved = () => void tasks.syncDidChange();
  cloud.onNotesChanged(() => void notes.syncDidChange());
  // Every Item opened, from wherever, is listed by the Command Menu's empty field.
  notes.onOpened = (id) => recent.record({ context: "notes", id });
  shell.pane("notes").append(new NotesView(notes).element);
  return { noteFiles, notes };
}

async function startBookmarks(
  storage: FileStorage,
  shell: Shell,
  navigation: Navigation,
  tasks: TasksModel,
  cloud: CloudBacking,
) {
  const bookmarkFiles = await BookmarkFiles.open(storage);
  const bookmarks = new BookmarksModel(bookmarkFiles, new PageDownloader(), () => tasks.allTags);
  bookmarkFiles.onSaved = () => cloud.bookmarksSaved();
  cloud.onBookmarksChanged(() => void bookmarks.syncDidChange());
  // The Tags file is shared: Tags a Bookmark added are known to the Tasks.
  bookmarkFiles.onTagsSaved = () => void tasks.syncDidChange();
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
  return { bookmarkFiles, bookmarks };
}

interface CommandMenuParts {
  core: Core;
  device: GPUDevice;
  font: Excalifont;
  shell: Shell;
  navigation: Navigation;
  gallery: Gallery;
  look: Look;
  recent: RecentItems;
  tasks: TasksModel;
  tasksView: TasksView;
  notes: NotesModel;
  bookmarks: BookmarksModel;
  stores: ConstructorParameters<typeof CommandMenuModel>[0]["stores"];
}

/** ⌘K / Ctrl-K: find any Item and run any Command; opening an Item goes the way a link to it does. */
function startCommandMenu(p: CommandMenuParts): void {
  const { navigation, gallery, look, tasks, notes, bookmarks } = p;
  const { themes, themeSetting, appearance } = look;
  const confirmation = new Confirmation();
  const commandMenu = new CommandMenuModel(
    {
      stores: p.stores,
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
      recent: () => p.recent.items(),
      diskFiles: () => ({
        canKeep: browserFilePicking.canOpen,
        drawingOpen: gallery.open !== undefined,
      }),
    },
    {
      openItem: (context, id, match) => {
        navigation.select(context);
        if (context === "notes") notes.open(id, match);
        else navigation.openItem(id);
      },
      addTask: ({ title, priority, tags, due }) => tasks.add(title, { priority, tags, due }),
      openNewTaskSheet: () => {
        navigation.select("tasks");
        p.tasksView.openNewTask();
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
      diskFile: (command) => {
        navigation.select("drawings");
        const drawing = gallery.open;
        if (command === "open") void openPicked(gallery, browserFilePicking);
        else if (command === "import") void importPicked(gallery, browserFilePicking);
        else if (!drawing) return;
        else if (command === "save-as") void saveAsPicked(gallery, browserFilePicking);
        else void exportOf(p.core, p.device, p.font, drawing).saveCopy();
      },
      goTo: (context) => navigation.select(context),
      openSettings: () => navigation.openSettings(),
      openFilter: (id) => navigation.selectList({ kind: "filter", id }),
      previewLook: (preview) => {
        themeSetting.preview(preview?.kind === "theme" ? (themes.find(preview.id) ?? null) : null);
        appearance.preview(preview?.kind === "appearance" ? preview.choice : null);
      },
      keepLook: (kept) => {
        themeSetting.preview(null);
        appearance.preview(null);
        if (kept.kind === "appearance") appearance.choice = kept.choice;
        else {
          const theme = themes.find(kept.id);
          if (theme) themeSetting.theme = theme;
        }
      },
      confirm: (message) => confirmation.show(message),
    },
  );
  new CommandMenuView(commandMenu, tasks);
  p.shell.openCommandMenu = () => commandMenu.open();
}

interface DrawingsParts {
  core: Core;
  device: GPUDevice;
  font: Excalifont;
  shell: Shell;
  navigation: Navigation;
  gallery: Gallery;
  look: Look;
  cloud: CloudBacking;
}

/** What the browser does with the files of `drawing`'s Save a Copy and Export. */
function exportOf(
  core: Core,
  device: GPUDevice,
  font: Excalifont,
  drawing: OpenDrawing,
): DrawingExport {
  return new DrawingExport(drawing, core, {
    save: downloadInBrowser,
    saveCopy: saveCopyInBrowser,
    copy: copyInBrowser,
    paint: (scope) => exportPng(device, font, drawing.editor, scope),
  });
}

/**
 * The Drawings pane: the Gallery, or the Canvas of the open Drawing. Returns the function that
 * shows what the Gallery says is open; it runs again on every Gallery change.
 */
function startDrawings(d: DrawingsParts): () => void {
  const { core, device, font, shell, navigation, gallery, cloud } = d;
  const { settings, appearance, showChromeColors } = d.look;
  const pane = shell.pane("drawings");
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
          openFile: browserFilePicking.canOpen
            ? () => void openPicked(gallery, browserFilePicking)
            : undefined,
          saveAs: browserFilePicking.canSaveAs
            ? () => void saveAsPicked(gallery, browserFilePicking)
            : undefined,
          diskFile: {
            state: () => drawing.diskFile,
            allowSaving: () => void drawing.allowSaving(),
            stopSaving: () => void gallery.stopSavingOpen(),
            takeLostFile: () => drawing.takeLostFile(),
          },
          drawingIn: (bytes) => readDrawing(core, bytes),
          settings,
          appearance,
          export: exportOf(core, device, font, drawing),
        });
        drawing.onMerged = drawing.onDiskFileChange = shown.refresh;
        // A Disk File found missing while opening is told at once.
        shown.refresh();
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
  return show;
}

interface Routes {
  shell: Shell;
  navigation: Navigation;
  sidebar: TasksSidebar;
  tasks: TasksModel;
  bookmarks: BookmarksModel;
  gallery: Gallery;
  recent: RecentItems;
}

/** Routing: what the address opens, once it is settled (an Item that is not there is closed by then). */
function followAddresses(r: Routes): void {
  const { navigation, recent } = r;
  const follow = () => {
    followAddress(r);
    const { selected, item } = navigation;
    if (item !== undefined && selected !== "books") recent.record({ context: selected, id: item });
  };
  navigation.onChange = follow;
  follow();
}

/**
 * The address decides what is open: no Item (or another Context) is the Gallery, the
 * Tasks list and the Bookmarks list, and an Item ID the Device does not have is dropped from the address.
 */
function followAddress({ shell, navigation, sidebar, tasks, bookmarks, gallery }: Routes): void {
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
  if (selected === "tasks" && task === undefined && !navigation.settings) {
    // The address names the list; one that names none (or a Filter that is gone) gets the list shown.
    const named = navigation.list;
    const known = named?.kind === "filters" || tasks.filters.some((f) => f.id === named?.id);
    if (named && known) tasks.list = named;
    else navigation.settleList(tasks.list);
  }
  tasks.openLinked(task);
  if (task !== undefined && !tasks.editing) return navigation.closeItem();
  if (drawing === undefined) void gallery.close();
  else if (gallery.openId === drawing) return;
  else if (gallery.drawings.some((entry) => entry.id === drawing))
    void gallery.openDrawing(drawing);
  else navigation.closeItem();
}
