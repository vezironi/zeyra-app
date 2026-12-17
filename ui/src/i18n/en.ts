import { onWindows, type Dict } from "./tr";

const bin = () => (onWindows() ? "Recycle Bin" : "Trash");
const items = (n: number) => (n === 1 ? "1 item" : `${n} items`);

export const en: Dict = {
  nav: { badge: { warning: "needs attention", problem: "has a problem" }, label: "Main menu", groups: { general: "General", cleanup: "Cleanup", computer: "Computer" }, home: "Home", overview: "Smart Care", health: "Computer Health", apps: "Apps", privacy: "Protection & Privacy", cleanup: "Cleanup", map: "Disk Map", large: "Large Files", duplicates: "Duplicates", history: "History", settings: "Settings" },
  cancel: "Cancel",
  window: { minimize: "Minimize", maximize: "Maximize or restore", close: "Close" },
  overview: {
    notScanned: "Not scanned yet",
    review: "Review and choose",
    seeResult: "See result",
    free: (total) => `free of ${total}`,
    noDisk: "Disk information could not be read.",
    canFree: (size) => `${size} can be freed`,
    measuring: "Measuring",
    freeSpace: "Free space",
    lastMove: "Last move",
    openMap: (disk) => `Open the map of ${disk}`,
  },
  health: {
    loadingPrograms: "Loading programs",
    loadingStartup: "Loading startup items",
    memory: "Memory",
    cpu: "Processor",
    of: (used, total) => `${used} / ${total}`,
    percent: (n) => `${n}%`,
    busiest: "Using the most",
    sortBy: "Sort by",
    openTaskManager: () => (onWindows() ? "Open Task Manager" : "Open System Monitor"),
    startup: "Startup items",
    startupText: "Turning an item off does not delete it; you can turn it back on any time.",
    noStartup: "No items start with the computer.",
    needsAdmin: "Needs administrator permission",
    source: {
      userRegistry: "This user",
      userFolder: "This user",
      userAutostart: "This user",
      machineRegistry: "All users",
      commonFolder: "All users",
      systemAutostart: "All users",
    },
  },
  home: {
    scanNow: "Scan now",
    freeable: "Can be freed",
    safePart: (size) => `${size} safe`,
    memoryOf: (total, pct) => `${pct}% of ${total}`,
    protected: "Protected",
    warning: "Needs a look",
    problem: "At risk",
    notes: (n) => (n === 1 ? "1 note" : `${n} notes`),
    atStartup: "Start with Windows",
    ofTotal: (n) => `of ${n}`,
    alerts: "Alerts",
    lowSpace: (disk, pct) => `Only ${pct}% free space is left on ${disk}.`,
    leftovers: (n) => (n === 1 ? "1 leftover from removed apps was found." : `${n} leftovers from removed apps were found.`),
    disks: "Disks",
    files: "Files",
    largeCount: (n) => (n === 1 ? "1 large file" : `${n} large files`),
    largeLimit: "100 MB and above",
    appCount: (n) => (n === 1 ? "1 app" : `${n} apps`),
    noMoves: "Nothing has been moved yet.",
    cpuUse: (v) => `Processor ${v}`,
  },
  privacy: {
    scanFailed: "Browser traces could not be read.",
    loadingSecurity: "Reading security status",
    security: "Security",
    unreadable: "The security status could not be read.",
    openSecurity: "Open Windows Security",
    on: "On",
    off: "Off",
    inactive: "Not active",
    outdated: "On, out of date",
    realTime: "Virus protection",
    definitions: "Virus definitions",
    daysAgo: (n) => (n === 0 ? "Updated today" : n === 1 ? "1 day ago" : `${n} days ago`),
    firewall: (profile) => (profile ? `Firewall (${profile})` : "Firewall"),
    profile: { Domain: "Domain", Private: "Private", Public: "Public" },
    traces: "Browser traces",
    tracesText: "History and cookies. Passwords, bookmarks and autofill are kept.",
    none: "No browser history or cookies were found.",
    signOut: "You will be signed out of every site.",
  },
  apps: {
    elapsed: "Time elapsed",
    stopWaiting: "Stop waiting",
    list: "Installed apps",
    none: "No installed apps were found.",
    loading: "Loading apps",
    search: "Search",
    sortBy: "Sort by",
    byName: "Name",
    bySize: "Size",
    remove: "Uninstall",
    removeOne: (name) => `Uninstall ${name}`,
    confirm: (name) => `Uninstall ${name}?`,
    confirmText: "This cannot be undone. The app's own uninstaller does the removal.",
    confirmPackages: "This cannot be undone. The package manager does the removal and may ask for your password.",
    packages: "Packages to be removed",
    blocked: (pkg) => `${pkg} is an essential system package; it cannot be removed.`,
    running: (name) => `${name} uninstaller is open`,
    runningText: "Finish the steps in the uninstaller.",
    checking: "Checking the removal",
    gone: (name) => `${name} was uninstalled.`,
    goneText: "Anything it left behind is listed below.",
    still: (name) => `${name} still looks installed.`,
    stillText: "If the uninstaller was cancelled, the app stays.",
    recheck: "Check again",
    leftovers: "Leftovers",
    leftoversText: "Data left behind by apps you removed with Zeyra. It goes to the trash and can be undone.",
    careRow: "Leftovers of removed apps",
  },
  care: {
    start: "Start care",
    step: { cleanup: "Scanning caches", disks: "Reading disks", duplicates: "Comparing duplicates" },
    stepText: "You can switch to other screens meanwhile.",
    split: (safe, review) => `${safe} safe · ${review} waiting for your review`,
    moveSafe: "Move safe items to the trash",
    confirmText: () =>
      `Items go to the ${bin()} and can be undone. Items to review, duplicates and large files are not moved. The selection on the Cleanup screen is not used; every safe item is moved.`,
    blocked: (size: string) => `${size} can be moved once the browser is closed.`,
    duplicates: "Duplicates",
    notSearched: "Not searched",
    alsoLarge: (n) => `Also ${n === 1 ? "1 large file" : `${n} large files`}`,
    largeText: "Being large is not the same as being unneeded; not counted in the total.",
  },
  usage: {
    system: "System",
    apps: "Apps",
    appData: "App data",
    developer: "Developer",
    documents: "Documents",
    photos: "Photos",
    videos: "Videos",
    music: "Music",
    archives: "Archives",
    trash: "Trash",
    other: "Other",
    unmeasured: "Unreadable",
  },
  category: {
    temp: { name: "Temporary files", what: "Files untouched for seven days. One could be a recovered document, so look before you delete." },
    thumbnails: { name: "Thumbnails", what: "Your file manager's image previews. They come back when you open the folder." },
    browserCache: { name: "Browser cache", what: "Copies of sites kept so they open faster. Your cookies, history and passwords stay." },
    packageCache: { name: "Package caches", what: "Downloads made by npm, pip and cargo. They download again when needed." },
    crashReports: { name: "Crash reports", what: "Records written when programs crash. You don't need them unless you plan to report a bug." },
    projectArtifacts: { name: "Project leftovers", what: "node_modules and Rust build output. They come back when you build the project again." },
    largeFile: { name: "Large file", what: "" },
    duplicate: { name: "Duplicate", what: "" },
    browserHistory: { name: "History", what: "The list of pages you visited. Bookmarks stay." },
    browserCookies: { name: "Cookies", what: "Sign-ins and preferences of sites. Removing them signs you out everywhere." },
    leftover: { name: "App leftovers", what: "Data left behind by an app you removed with Zeyra." },
    mapItem: { name: "Disk Map", what: "" },
    systemPackageCache: { name: "System package cache", what: "Download files of installed packages. Asks for your password and skips the trash." },
  },
  files: {
    allDisks: "All disks",
    otherDisk: "Other",
    diskSection: (disk: string, n: number, size: string) => `${disk} · ${n} ${n === 1 ? "file" : "files"} · ${size}`,
    onDisk: (n: number, disk: string) => `${n} ${n === 1 ? "file is" : "files are"} on ${disk}.`,
    readLabel: "Read",
    readProgress: (files: string, size: string) => `${files} files · ${size} read`,
    reading: "Reading your disks",
    readingText: "This can take about half a minute. You can use other screens meanwhile.",
    largeText: "Files that take up a lot of space. System and installed program folders are left out.",
    total: (n, size) => `${n === 1 ? "1 file" : `${n} files`}, ${size}`,
    noLarge: "No large files match these filters.",
    kind: "Type",
    allKinds: "All types",
    limit: "Minimum size",
    duplicatesText: "Photos, videos, music, documents and archives with exactly the same content.",
    waste: (n, size) => `${n === 1 ? "1 group" : `${n} groups`}, ${size} extra`,
    search: "Find duplicates",
    stop: "Stop",
    comparing: "Comparing files",
    comparingText: "Sizes are compared first, then contents.",
    compared: (done, total) => `${done} / ${total}`,
    noDuplicates: "No duplicate files found.",
    copies: (n, size) => `${n} identical files, ${size} extra`,
    keepOldest: "Keep the oldest",
    keepNewest: "Keep the newest",
    clear: "Clear selection",
    more: (n) => `Show more, ${n} groups left`,
    mapText: "How much space your folders take up.",
    disk: "Disk",
    place: "Location",
    contents: "Contents",
    protected: "Protected, can't be moved from here.",
    unreadable: "Unreadable",
    movedItems: (n) => `${items(n)} moved to trash`,
    warning: {
      program: "There is a working program inside. It won't open if you move it.",
      synced: "This place is synced. Moving it also deletes it from the cloud and your other devices.",
      noCopyLeft: "At least one of these files will have no copy left once your selection is gone.",
    },
    rest: (n, size) => `${n} more small items, ${size}`,
    emptyFolder: "Nothing in this folder takes up space.",
    openHere: "Open in file manager",
    confirmOne: (name, size) => `Move ${name}, ${size} to the trash?`,
    moving: "Moving to trash",
    lastResult: "Last move",
  },
  safety: { safe: "Safe", review: "Review" },
  cleanup: {
    idleTitle: "Let's see where you can free up space",
    idleText: "Scanning changes nothing. You decide what goes afterwards.",
    foldersHint: "To include project leftovers such as node_modules, add your project folder in Settings.",
    scan: "Scan",
    rescan: "Scan again",
    stop: "Stop scanning",
    scanning: "Scanning",
    found: (size) => `${size} found so far.`,
    total: (size) => `${size} can be freed`,
    safeShare: (size) => `${size} comes back on its own. The rest is up to you.`,
    nothing: "Nothing to clean up",
    nothingText: "No built-up files were found in the places we know.",
    unreadable: "Some places could not be read and are not included.",
    items,
    closeFirst: (app) => `Close ${app} first, then scan again.`,
    reveal: "Show in folder",
    selected: "Selected",
    move: "Move to trash",
    confirm: (n, size) => `Move ${items(n)}, ${size} to the trash?`,
    confirmText: () => `Items go to the ${bin()}. You can undo this if you change your mind.`,
    moving: (done, total) => `Moving to trash: ${done} / ${total}`,
    deletePackages: "Delete package cache",
    deletingPackages: "Deleting package cache",
    confirmPackages: (size) => `Delete ${size} of package files?`,
    confirmPackagesText: "This can't be undone. Your installed programs are not affected.",
    packagesDone: (size) => `${size} freed.`,
  },
  result: {
    title: (size) => `${size} moved to trash`,
    nothing: "Nothing was moved",
    text: "The space is freed when the trash is emptied.",
    skipped: (n) => `${items(n)} skipped`,
    failed: (n) => `${items(n)} could not be moved`,
    unlocated: (n) => `${items(n)} moved but not found in the trash yet. Undo will look again.`,
  },
  toast: {
    label: "Notification",
    moved: "Moved to the trash",
    undo: "Undo the move",
    undone: "Restored",
    partial: "Some items could not be restored",
    history: "See in History",
  },
  op: {
    undo: "Undo",
    purge: "Permanently delete what Zeyra moved",
    purgeYes: "Delete permanently",
    purgeTitle: "Permanently delete what was moved here?",
    purgeText: "Permanently deleted items can't be recovered. Other files in your trash are left alone.",
    purged: (size) => `${size} freed.`,
    purgeFailed: (n) => `${items(n)} could not be deleted. A program may be using them.`,
    restored: (n) => `${items(n)} restored.`,
    restoredPartly: (n) => `${items(n)} restored, but deletion had already started, so parts may be missing.`,
    gone: (n) => (n === 1 ? "The item is no longer in the trash." : `${n} items are no longer in the trash.`),
    failed: (n, why) => `${items(n)} could not be restored: ${why}`,
    browserOpen: (browser) => `Close ${browser} first, then undo again.`,
    stranded: (path) =>
      `The file left the trash but could not be given its name because a program is using it. Close the program and press Undo again. It is now at: ${path}`,
    collisionTitle: "A file with the same name is already here",
    collisionText: "The existing file stays as it is. We can place the one from the trash next to it as a copy.",
    skip: "Skip",
    asCopy: "Restore as a copy",
  },
  history: {
    loading: "Loading history",
    empty: "You haven't moved anything yet",
    emptyText: "Items you move are listed here. You can undo while they are in the trash.",
    moved: (n, size) => `${items(n)}, ${size}`,
    details: "Items",
    state: {
      pending: "Waiting",
      moving: "Moving",
      trashed: "In trash",
      unlocated: "To be found in trash",
      skipped: "Skipped",
      failed: "Not moved",
      restored: "Restored",
      purged: "Permanently deleted",
      purgeFailed: "Deletion interrupted",
    },
  },
  update: {
    label: "Update",
    ready: (v: string) => `Zeyra ${v} is ready.`,
    installing: (v: string) => `Installing Zeyra ${v}…`,
    failed: "The update could not be installed.",
    install: "Install",
    download: "Download",
  },
  settings: {
    about: "About",
    version: (v: string) => `Zeyra ${v}`,
    check: "Check for updates",
    checking: "Checking…",
    upToDate: "Zeyra is up to date.",
    devBuild: "Development builds are not updated.",
    checkFailed: (e: string) => `Could not check: ${e}`,
    autoUpdate: "Update automatically",
    autoUpdateText: "New versions are downloaded and installed at launch.",
    support: "Support Zeyra",
    supportText: "Zeyra is free. If you like it, you can buy me a coffee.",
    coffee: "Buy me a coffee",
    saved: "Saved",
    scanning: "Scanning",
    scanOnStart: "Scan on start",
    scanOnStartText: "Zeyra scans caches when it opens. Scanning changes nothing.",
    largeThreshold: "Large file threshold",
    alerts: "Alerts",
    lowSpace: "Low space alert",
    definitions: "Virus definitions alert",
    days: (n) => (n === 1 ? "1 day" : `${n} days`),
    startup: "Startup",
    startWithComputer: "Start with the computer",
    startWithComputerText: "Adds or removes only Zeyra's own startup entry, for this user.",
    language: "Language",
    systemLanguage: "System language",
    theme: "Appearance",
    system: "Same as system",
    light: "Light",
    dark: "Dark",
    scanFolders: "Project folders",
    scanFoldersText: "Project leftovers are searched for only in these folders.",
    excluded: "Folders to leave alone",
    excludedText: "Zeyra never moves these folders or anything inside them.",
    add: "Add folder",
    remove: (path) => `Remove ${path} from the list`,
    removeShort: "Remove",
    wasReset: "The settings file could not be read and was reset. Add the folders to leave alone again.",
    openSettings: "Open settings",
    historyWasReset:
      "The history file was damaged and has been started again. If items you moved earlier are still in the trash, you can restore them there.",
    gotIt: "Got it",
  },
  welcome: {
    title: "Frees up space and leaves the decision to you",
    does: "What it does",
    doesList: [
      "Finds files that come back on their own and forgotten leftovers.",
      "Tells you what each one is and what happens if it goes.",
      "Moves what you pick to the trash, so you can undo while it is there.",
    ],
    doesnt: "What it doesn't do",
    doesntList: [
      "Delete anything without asking you.",
      "Touch your passwords, cookies or history.",
      "Connect to the internet or ask for an account.",
    ],
    start: "Get started",
  },
  reason: (r) => {
    switch (r.kind) {
      case "protected":
        return "It is in a protected place.";
      case "changed":
        return "It changed after the scan. Scan again.";
      case "missing":
        return "It is no longer there.";
      case "inUse":
        return "A program is using it. Close it and scan again.";
      case "permissionDenied":
        return "You don't have permission to move it.";
      case "trashUnavailable":
        return "It can't go to the trash, so it was left alone.";
      case "blocked":
        return "The program using it is open. Close it and scan again.";
      case "lastCopy":
        return "No intact copy would have been left, so it was left alone.";
      case "unknownItem":
        return "It was not in the scan.";
      case "other":
        return `Unexpected error: ${r.detail}`;
    }
  },
  error: (e) => {
    switch (e.kind) {
      case "scanExpired":
        return "This scan is no longer valid. Scan again.";
      case "quotaExceeded":
        return "There isn't enough room in the Recycle Bin. Select less or empty the bin.";
      case "trashUnreadable":
        return `The ${bin()} can't be read. Undo would not work, so nothing was moved.`;
      case "notAllowed":
        return "This place is protected and can't be moved from here.";
      case "partlyUnreadable":
        return "Part of this folder can't be read. It was left alone because its contents are unknown.";
      case "cloudOnly":
        return "It contains files that exist only in the cloud. Moving them could download them, so it was left alone.";
      case "blocked":
        return `${e.detail} is an essential system package; it cannot be removed.`;
      case "busy":
        return `Wait for the ${e.detail} uninstaller to finish first.`;
      case "itemChanged":
        return "The item changed; the list was refreshed.";
      case "cancelled":
        return "Cancelled.";
      case "historyCorrupt":
        return "The history file is damaged. Restart Zeyra.";
      case "db":
        return `The history record could not be written: ${e.detail}`;
      case "io":
        return `The action could not be completed: ${e.detail}`;
    }
  },
};
