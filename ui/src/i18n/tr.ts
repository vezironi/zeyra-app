import type { CoreError } from "../bindings/CoreError";
import type { Reason } from "../bindings/Reason";
import type { RecordState } from "../bindings/RecordState";
import type { StartupSource } from "../bindings/StartupSource";
import type { UsageKind } from "../bindings/UsageKind";

export const onWindows = () => navigator.userAgent.includes("Windows");
const bin = (windows: string, linux: string) => (onWindows() ? windows : linux);

const accusative: Record<string, string> = {
  Chrome: "Chrome'u",
  Edge: "Edge'i",
  Brave: "Brave'i",
  Firefox: "Firefox'u",
};

export const tr = {
  nav: { badge: { warning: "uyarı var", problem: "sorun var" }, label: "Ana menü", groups: { general: "Genel", cleanup: "Temizlik", computer: "Bilgisayar" }, home: "Ana Sayfa", overview: "Akıllı Bakım", health: "Bilgisayar Sağlığı", apps: "Uygulamalar", privacy: "Koruma ve Gizlilik", cleanup: "Temizlik", map: "Disk Haritası", large: "Büyük Dosyalar", duplicates: "Kopyalar", history: "Geçmiş", settings: "Ayarlar" },
  cancel: "Vazgeç",
  window: { minimize: "Küçült", maximize: "Büyüt veya eski boyutuna getir", close: "Kapat" },
  overview: {
    notScanned: "Henüz taranmadı",
    review: "İncele ve seç",
    seeResult: "Sonucu gör",
    free: (total: string) => `boş, toplam ${total}`,
    noDisk: "Disk bilgisi okunamadı.",
    canFree: (size: string) => `${size} açılabilir`,
    measuring: "Ölçülüyor",
    freeSpace: "Boş alan",
    lastMove: "Son taşıma",
    openMap: (disk: string) => `${disk} haritasını aç`,
  },
  health: {
    loadingPrograms: "Programlar yükleniyor",
    loadingStartup: "Başlangıç öğeleri yükleniyor",
    memory: "Bellek",
    cpu: "İşlemci",
    of: (used: string, total: string) => `${used} / ${total}`,
    percent: (n: number) => `%${n}`,
    busiest: "Çok kaynak kullananlar",
    sortBy: "Sıralama",
    openTaskManager: (): string => (onWindows() ? "Görev Yöneticisi'nde aç" : "Sistem İzleyicisi'nde aç"),
    startup: "Başlangıç öğeleri",
    startupText: "Kapatılan öğe silinmez; istediğin zaman yeniden açabilirsin.",
    noStartup: "Başlangıçta açılan bir öğe bulunamadı.",
    needsAdmin: "Yönetici izni gerekir",
    source: {
      userRegistry: "Bu kullanıcı",
      userFolder: "Bu kullanıcı",
      userAutostart: "Bu kullanıcı",
      machineRegistry: "Bütün kullanıcılar",
      commonFolder: "Bütün kullanıcılar",
      systemAutostart: "Bütün kullanıcılar",
    } satisfies Record<StartupSource, string>,
  },
  home: {
    scanNow: "Şimdi tara",
    freeable: "Yer açılabilir",
    safePart: (size: string) => `${size} güvenli`,
    memoryOf: (total: string, pct: number) => `${total}'ın %${pct}'i`,
    protected: "Korunuyor",
    warning: "Uyarı var",
    problem: "Sorun var",
    notes: (n: number) => `${n} uyarı`,
    atStartup: "Açılışta başlayan",
    ofTotal: (n: number) => `${n} öğeden`,
    alerts: "Uyarılar",
    lowSpace: (disk: string, pct: number) => `${disk} diskinde %${pct} boş yer kaldı.`,
    leftovers: (n: number) => `Kaldırılan uygulamalardan ${n} kalıntı bulundu.`,
    disks: "Diskler",
    files: "Dosyalar",
    largeCount: (n: number) => `${n} büyük dosya`,
    largeLimit: "100 MB ve üstü",
    appCount: (n: number) => `${n} uygulama`,
    noMoves: "Henüz bir şey taşınmadı.",
    cpuUse: (v: string) => `İşlemci ${v}`,
  },
  privacy: {
    scanFailed: "Tarayıcı izleri okunamadı.",
    loadingSecurity: "Güvenlik durumu okunuyor",
    security: "Güvenlik",
    unreadable: "Güvenlik durumu okunamadı.",
    openSecurity: "Windows Güvenlik'i aç",
    on: "Açık",
    off: "Kapalı",
    inactive: "Etkin değil",
    outdated: "Açık, güncel değil",
    realTime: "Virüs koruması",
    definitions: "Virüs tanımları",
    daysAgo: (n: number) => (n === 0 ? "Bugün güncellendi" : `${n} gün önce`),
    firewall: (profile: string) => (profile ? `Güvenlik duvarı (${profile})` : "Güvenlik duvarı"),
    profile: { Domain: "Etki alanı", Private: "Özel", Public: "Ortak" },
    traces: "Tarayıcı izleri",
    tracesText: "Geçmiş ve çerezler. Parolalar, yer imleri ve otomatik doldurma korunur.",
    none: "Tarayıcı geçmişi veya çerezi bulunamadı.",
    signOut: "Bütün sitelerden çıkış yapılır.",
  },
  apps: {
    elapsed: "Geçen süre",
    stopWaiting: "Beklemeyi bırak",
    list: "Kurulu uygulamalar",
    none: "Kurulu uygulama bulunamadı.",
    loading: "Uygulamalar yükleniyor",
    search: "Ara",
    sortBy: "Sıralama",
    byName: "Ad",
    bySize: "Boyut",
    remove: "Kaldır",
    removeOne: (name: string) => `${name} kaldır`,
    confirm: (name: string) => `${name} kaldırılsın mı?`,
    confirmText: "Bu işlem geri alınamaz. Kaldırma uygulamanın kendi kaldırıcısıyla yapılır.",
    confirmPackages: "Bu işlem geri alınamaz. Kaldırma paket yöneticisiyle yapılır ve parolanı isteyebilir.",
    packages: "Silinecek paketler",
    blocked: (pkg: string) => `${pkg} sistemin temel parçası; kaldırılamaz.`,
    running: (name: string) => `${name} kaldırıcısı açık`,
    runningText: "Kaldırıcıdaki adımları tamamla.",
    checking: "Kaldırma denetleniyor",
    gone: (name: string) => `${name} kaldırıldı.`,
    goneText: "Geride kalan verisi varsa aşağıda listelenir.",
    still: (name: string) => `${name} hâlâ kurulu görünüyor.`,
    stillText: "Kaldırıcı iptal edildiyse uygulama yerinde kalır.",
    recheck: "Yeniden kontrol et",
    leftovers: "Kalıntılar",
    leftoversText: "Zeyra ile kaldırdığın uygulamalardan kalan veriler. Çöpe taşınır ve geri alınabilir.",
    careRow: "Kaldırılan uygulamaların kalıntıları",
  },
  care: {
    start: "Bakımı başlat",
    step: { cleanup: "Önbellekler taranıyor", disks: "Diskler okunuyor", duplicates: "Kopyalar karşılaştırılıyor" },
    stepText: "Bu sırada başka ekranlara geçebilirsin.",
    split: (safe: string, review: string) => `${safe} güvenli · ${review} incelemeni bekliyor`,
    moveSafe: "Güvenli olanları çöpe taşı",
    confirmText: () =>
      `Öğeler ${bin("Geri Dönüşüm Kutusu'na", "Çöp'e")} gider ve geri alınabilir. İncelenecekler, kopyalar ve büyük dosyalar taşınmaz. Temizlik ekranındaki seçim dikkate alınmaz; bütün güvenli öğeler taşınır.`,
    blocked: (size: string) => `${size} tarayıcı kapanınca taşınabilir.`,
    duplicates: "Kopyalar",
    notSearched: "Aranmadı",
    alsoLarge: (n: number) => `Ayrıca ${n} büyük dosya var`,
    largeText: "Büyük olmak gereksiz olmak değildir; toplama katılmaz.",
  },
  usage: {
    system: "Sistem",
    apps: "Uygulamalar",
    appData: "Uygulama verisi",
    developer: "Geliştirici",
    documents: "Belgeler",
    photos: "Fotoğraflar",
    videos: "Videolar",
    music: "Müzik",
    archives: "Arşivler",
    trash: "Çöp",
    other: "Diğer",
    unmeasured: "Okunamayan",
  } satisfies Record<UsageKind, string>,
  category: {
    temp: { name: "Geçici dosyalar", what: "Yedi gündür dokunulmamış dosyalar. Kurtarılmış bir belge olabilir, silmeden göz at." },
    thumbnails: { name: "Küçük resimler", what: "Dosya yöneticisinin resim önizlemeleri. Klasörü açınca yeniden oluşur." },
    browserCache: { name: "Tarayıcı önbelleği", what: "Sitelerin hızlı açılsın diye saklanan kopyaları. Çerezlerin, geçmişin ve parolaların kalır." },
    packageCache: { name: "Paket önbellekleri", what: "npm, pip ve cargo'nun indirdikleri. Gerekince yeniden iner." },
    crashReports: { name: "Çökme raporları", what: "Programlar çökünce yazılan kayıtlar. Bir hatayı bildirmeyeceksen gerekmez." },
    projectArtifacts: { name: "Proje artıkları", what: "node_modules ve Rust derleme çıktıları. Projeyi yeniden kurunca geri gelir." },
    largeFile: { name: "Büyük dosya", what: "" },
    duplicate: { name: "Kopya", what: "" },
    browserHistory: { name: "Geçmiş", what: "Ziyaret ettiğin sayfaların listesi. Yer imlerin kalır." },
    browserCookies: { name: "Çerezler", what: "Sitelerin oturum ve tercih bilgileri. Silinince bütün sitelerden çıkış yapılır." },
    leftover: { name: "Uygulama kalıntısı", what: "Zeyra ile kaldırdığın bir uygulamanın geride kalan verisi." },
    mapItem: { name: "Disk Haritası", what: "" },
    systemPackageCache: { name: "Sistem paket önbelleği", what: "Kurulmuş paketlerin indirme dosyaları. Parolanı ister ve çöpe uğramadan silinir." },
  },
  files: {
    allDisks: "Tüm diskler",
    otherDisk: "Diğer",
    diskSection: (disk: string, n: number, size: string) => `${disk} · ${n} dosya · ${size}`,
    onDisk: (n: number, disk: string) => `${n} dosya ${disk} diskinde.`,
    readLabel: "Okunan",
    readProgress: (files: string, size: string) => `${files} dosya · ${size} okundu`,
    reading: "Diskler okunuyor",
    readingText: "Yarım dakika kadar sürebilir. Bu sırada başka ekranlara geçebilirsin.",
    largeText: "Çok yer kaplayan dosyalar. Sistem ve kurulu program klasörleri listelenmez.",
    total: (n: number, size: string) => `${n} dosya, ${size}`,
    noLarge: "Bu süzgeçlere uyan büyük dosya yok.",
    kind: "Tür",
    allKinds: "Bütün türler",
    limit: "En küçük boyut",
    duplicatesText: "İçeriği birebir aynı olan fotoğraf, video, müzik, belge ve arşivler.",
    waste: (n: number, size: string) => `${n} grup, fazladan ${size}`,
    search: "Kopyaları ara",
    stop: "Durdur",
    comparing: "Dosyalar karşılaştırılıyor",
    comparingText: "Önce boyutlar, sonra içerikler karşılaştırılır.",
    compared: (done: string, total: string) => `${done} / ${total}`,
    noDuplicates: "Kopya dosya bulunamadı.",
    copies: (n: number, size: string) => `${n} aynı dosya, fazladan ${size}`,
    keepOldest: "En eskisi kalsın",
    keepNewest: "En yenisi kalsın",
    clear: "Seçimi kaldır",
    more: (n: number) => `${n} grup daha var, devamını göster`,
    mapText: "Klasörlerin ne kadar yer kapladığı.",
    disk: "Disk",
    place: "Konum",
    contents: "İçindekiler",
    protected: "Korunuyor, buradan taşınamaz.",
    unreadable: "Okunamadı",
    movedItems: (n: number) => `${n} öğe çöpe taşındı`,
    warning: {
      program: "İçinde çalışan bir program var. Taşırsan program açılmaz.",
      synced: "Bu yer eşitleniyor. Taşırsan buluttan ve diğer cihazlarından da silinir.",
      noCopyLeft: "Seçtiklerin gidince bu dosyalardan en az birinin kopyası kalmayacak.",
    },
    rest: (n: number, size: string) => `${n} küçük öğe daha, ${size}`,
    emptyFolder: "Bu klasörde yer kaplayan bir şey yok.",
    openHere: "Dosya yöneticisinde aç",
    confirmOne: (name: string, size: string) => `${name}, ${size} çöpe taşınsın mı?`,
    moving: "Çöpe taşınıyor",
    lastResult: "Son taşıma",
  },
  safety: { safe: "Güvenli", review: "İncele" },
  cleanup: {
    idleTitle: "Nerede yer açılabileceğine bakalım",
    idleText: "Tarama hiçbir şeyi değiştirmez. Neyin gideceğine sonra sen karar verirsin.",
    foldersHint: "node_modules gibi proje artıklarını da görmek için Ayarlar'dan proje klasörünü ekle.",
    scan: "Tara",
    rescan: "Yeniden tara",
    stop: "Taramayı durdur",
    scanning: "Taranıyor",
    found: (size: string) => `Şimdiye kadar ${size} bulundu.`,
    total: (size: string) => `${size} yer açılabilir`,
    safeShare: (size: string) => `${size} kendiliğinden yeniden oluşur. Kalanına sen karar ver.`,
    nothing: "Temizlenecek bir şey yok",
    nothingText: "Bildiğimiz yerlerde birikmiş dosya bulunamadı.",
    unreadable: "Bazı yerler okunamadı ve sonuca katılmadı.",
    items: (n: number) => `${n} öğe`,
    closeFirst: (app: string) => `Önce ${accusative[app] ?? app} kapat, sonra yeniden tara.`,
    reveal: "Klasörde göster",
    selected: "Seçili",
    move: "Çöpe taşı",
    confirm: (n: number, size: string) => `${n} öğe, ${size} çöpe taşınsın mı?`,
    confirmText: () => `Öğeler ${bin("Geri Dönüşüm Kutusu'na", "Çöp'e")} gider. Fikrini değiştirirsen geri alabilirsin.`,
    moving: (done: number, total: number) => `Çöpe taşınıyor: ${done} / ${total}`,
    deletePackages: "Paket önbelleğini sil",
    deletingPackages: "Paket önbelleği siliniyor",
    confirmPackages: (size: string) => `${size} paket dosyası silinsin mi?`,
    confirmPackagesText: "Bu işlem geri alınamaz. Kurulu programların etkilenmez.",
    packagesDone: (size: string) => `${size} yer açıldı.`,
  },
  result: {
    title: (size: string) => `${size} çöpe taşındı`,
    nothing: "Hiçbir öğe taşınmadı",
    text: "Yer, çöp boşaltılınca açılacak.",
    skipped: (n: number) => `${n} öğe atlandı`,
    failed: (n: number) => `${n} öğe taşınamadı`,
    unlocated: (n: number) =>
      `${n} öğe taşındı ama çöpte henüz bulunamadı. Geri alırken yeniden aranacak.`,
  },
  toast: {
    label: "Bildirim",
    moved: "Çöpe taşındı",
    undo: "Taşımayı geri al",
    undone: "Geri yüklendi",
    partial: "Bir kısmı geri yüklenemedi",
    history: "Geçmiş'te gör",
  },
  op: {
    undo: "Geri al",
    purge: "Zeyra'nın taşıdıklarını kalıcı sil",
    purgeYes: "Kalıcı sil",
    purgeTitle: "Bu işlemde taşınanlar kalıcı silinsin mi?",
    purgeText: "Kalıcı silinen öğeler geri alınamaz. Çöpteki diğer dosyalarına dokunulmaz.",
    purged: (size: string) => `${size} yer açıldı.`,
    purgeFailed: (n: number) => `${n} öğe silinemedi. Bir program kullanıyor olabilir.`,
    restored: (n: number) => `${n} öğe geri alındı.`,
    restoredPartly: (n: number) => `${n} öğe geri alındı, ama silme yarıda kaldığı için bir kısmı eksik olabilir.`,
    gone: (n: number) => (n === 1 ? "Öğe artık çöpte değil." : `${n} öğe artık çöpte değil.`),
    failed: (n: number, why: string) => `${n} öğe geri alınamadı: ${why}`,
    browserOpen: (browser: string) => `Önce ${accusative[browser] ?? browser} kapat, sonra yeniden geri al.`,
    stranded: (path: string) =>
      `Dosya çöpten çıktı ama bir program kullandığı için adı verilemedi. Programı kapatıp yeniden Geri al'a bas. Şu anki yeri: ${path}`,
    collisionTitle: "Burada aynı adlı bir dosya var",
    collisionText: "Var olan dosyaya dokunulmaz. Çöptekini yanına kopya adıyla getirebiliriz.",
    skip: "Atla",
    asCopy: "Kopya olarak geri al",
  },
  history: {
    loading: "Geçmiş yükleniyor",
    empty: "Henüz bir şey taşımadın",
    emptyText: "Taşıdığın öğeler burada listelenir. Çöpte durdukları sürece geri alabilirsin.",
    moved: (n: number, size: string) => `${n} öğe, ${size}`,
    details: "Öğeler",
    state: {
      pending: "Bekliyor",
      moving: "Taşınıyor",
      trashed: "Çöpte",
      unlocated: "Çöpte aranacak",
      skipped: "Atlandı",
      failed: "Taşınamadı",
      restored: "Geri alındı",
      purged: "Kalıcı silindi",
      purgeFailed: "Silme yarıda kaldı",
    } satisfies Record<RecordState, string>,
  },
  update: {
    label: "Güncelleme",
    ready: (v: string) => `Zeyra ${v} hazır.`,
    installing: (v: string) => `Zeyra ${v} kuruluyor…`,
    failed: "Güncelleme kurulamadı.",
    install: "Kur",
    download: "İndir",
  },
  settings: {
    about: "Hakkında",
    version: (v: string) => `Zeyra ${v}`,
    check: "Güncellemeleri denetle",
    checking: "Denetleniyor…",
    upToDate: "Zeyra güncel.",
    devBuild: "Geliştirme sürümünde güncelleme yok.",
    checkFailed: (e: string) => `Denetlenemedi: ${e}`,
    autoUpdate: "Otomatik güncelle",
    autoUpdateText: "Yeni sürüm açılışta indirilip kurulur.",
    support: "Zeyra'yı destekle",
    supportText: "Zeyra ücretsiz. Beğendiysen bir kahve ısmarlayabilirsin.",
    coffee: "Kahve ısmarla",
    saved: "Kaydedildi",
    scanning: "Tarama",
    scanOnStart: "Açılışta tara",
    scanOnStartText: "Zeyra açılınca önbellekleri kendiliğinden tarar. Tarama hiçbir şeyi değiştirmez.",
    largeThreshold: "Büyük dosya eşiği",
    alerts: "Uyarılar",
    lowSpace: "Boş yer uyarısı",
    definitions: "Virüs tanımı uyarısı",
    days: (n: number) => `${n} gün`,
    startup: "Başlangıç",
    startWithComputer: "Bilgisayar açılınca başlat",
    startWithComputerText: "Yalnızca bu kullanıcı için Zeyra'nın kendi başlangıç kaydı eklenir veya kaldırılır.",
    language: "Dil",
    systemLanguage: "Sistem dili",
    theme: "Görünüm",
    system: "Sistemle aynı",
    light: "Açık",
    dark: "Koyu",
    scanFolders: "Proje klasörleri",
    scanFoldersText: "Proje artıkları yalnızca bu klasörlerde aranır.",
    excluded: "Dokunulmayacak klasörler",
    excludedText: "Zeyra bu klasörleri ve içindekileri hiçbir zaman taşımaz.",
    add: "Klasör ekle",
    remove: (path: string) => `${path} klasörünü listeden çıkar`,
    removeShort: "Çıkar",
    wasReset: "Ayar dosyası okunamadı ve sıfırlandı. Dokunulmayacak klasörlerini yeniden ekle.",
    openSettings: "Ayarları aç",
    historyWasReset:
      "Geçmiş dosyası bozuktu ve yeniden başlatıldı. Önceden taşıdıkların hâlâ çöpteyse oradan elle geri alabilirsin.",
    gotIt: "Anladım",
  },
  welcome: {
    title: "Bilgisayarında yer açar, kararı sana bırakır",
    does: "Ne yapar",
    doesList: [
      "Yeniden oluşan dosyaları ve unutulmuş artıkları bulur.",
      "Her birinin ne olduğunu ve silinirse ne olacağını söyler.",
      "Seçtiklerini çöpe taşır; çöpte durdukları sürece geri alabilirsin.",
    ],
    doesnt: "Ne yapmaz",
    doesntList: [
      "Sana sormadan bir şey silmez.",
      "Parolalarına, çerezlerine ve geçmişine dokunmaz.",
      "İnternete bağlanmaz, hesap istemez.",
    ],
    start: "Başla",
  },
  reason: (r: Reason): string => {
    switch (r.kind) {
      case "protected":
        return "Korunan bir yerde.";
      case "changed":
        return "Taramadan sonra değişti. Yeniden tara.";
      case "missing":
        return "Artık yerinde değil.";
      case "inUse":
        return "Bir program kullanıyor. Kapatıp yeniden tara.";
      case "permissionDenied":
        return "Bu öğeyi taşıma iznin yok.";
      case "trashUnavailable":
        return "Bu öğe çöpe gidemiyor, o yüzden dokunulmadı.";
      case "blocked":
        return "Kullanan program açık. Kapatıp yeniden tara.";
      case "lastCopy":
        return "Geriye sağlam bir kopyası kalmayacaktı, o yüzden dokunulmadı.";
      case "unknownItem":
        return "Taramada yoktu.";
      case "other":
        return `Beklenmeyen hata: ${r.detail}`;
    }
  },
  error: (e: CoreError): string => {
    switch (e.kind) {
      case "scanExpired":
        return "Bu tarama artık geçerli değil. Yeniden tara.";
      case "quotaExceeded":
        return "Geri Dönüşüm Kutusu'nda yeterli yer yok. Seçimi azalt veya kutuyu boşalt.";
      case "trashUnreadable":
        return `${bin("Geri Dönüşüm Kutusu", "Çöp")} okunamıyor. Geri alma çalışmayacağı için hiçbir şey taşınmadı.`;
      case "notAllowed":
        return "Bu yer korunuyor, buradan taşınamaz.";
      case "partlyUnreadable":
        return "Klasörün bir kısmı okunamıyor. İçinde ne olduğu bilinmediği için taşınmadı.";
      case "cloudOnly":
        return "İçinde yalnızca bulutta duran dosyalar var. Taşımak onları indirebileceği için dokunulmadı.";
      case "blocked":
        return `${e.detail} sistemin temel parçası; kaldırılamaz.`;
      case "busy":
        return `Önce ${e.detail} kaldırıcısının bitmesini bekle.`;
      case "itemChanged":
        return "Öğe değişmiş, liste yenilendi.";
      case "cancelled":
        return "İşlem iptal edildi.";
      case "historyCorrupt":
        return "Geçmiş dosyası bozuk. Zeyra'yı yeniden başlat.";
      case "db":
        return `Geçmiş kaydı yazılamadı: ${e.detail}`;
      case "io":
        return `İşlem tamamlanamadı: ${e.detail}`;
    }
  },
};

export type Dict = typeof tr;
