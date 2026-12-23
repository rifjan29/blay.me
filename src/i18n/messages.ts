import type {
  BreakSource,
  BreakStatus,
  Category,
  DimensionId,
  DisplayMode,
  Language,
  NotificationAction,
  NotificationKind,
  Severity,
  UnavailabilityReason,
  WellbeingState,
} from "../lib/ipc/types";
import type { SceneId } from "../features/relax/scenes";
import type { SoundscapeId } from "../features/relax/audio";
import type { BondRankId } from "../lib/companion";

export interface Messages {
  app: {
    tagline: string;
    loadingTitle: string;
    loadingBody: string;
    startingServices: string;
    unavailableTitle: string;
    retry: string;
    invalidThemeTitle: string;
    invalidThemeBody: string;
    invalidThemeAction: string;
    navWorkspace: string;
    navOverview: string;
    navSettings: string;
    navWellbeing: string;
    openRelax: string;
    showWidget: string;
    hideWidget: string;
    minimizeToWidget: string;
    localOnlyBadge: string;
    localOnlyNote: string;
    widgetOnTop: string;
    widgetNormal: string;
    displayModes: Record<DisplayMode, string>;
    storageRecovered: (detail: string) => string;
    storageDegraded: (detail: string | null) => string;
    dismissNotice: string;
    dismissError: string;
    languageLabel: string;
  };
  widget: {
    ariaLabel: string;
    dragAria: string;
    dragTitle: string;
    bodyAria: string;
    bodyTitle: string;
    pillAria: string;
    pillTitle: string;
    expand: string;
    relax: string;
    relaxBreakDue: string;
    options: string;
    closeOptions: string;
    hide: string;
    opacity: string;
    width: string;
    sizePresetsAria: string;
    presets: {
      compact: string;
      standard: string;
      wide: string;
    };
    pinOnTop: string;
    pinOnTopAria: string;
    normalWindow: string;
    paused: string;
    pending: string;
    notAvailable: string;
    dismissError: string;
    metrics: {
      screen: string;
      cpu: string;
      ram: string;
      disk: string;
      temp: string;
      battery: string;
      net: string;
    };
    tooltips: {
      screen: string;
      cpu: string;
      ram: string;
      disk: string;
      temp: string;
      battery: string;
      net: string;
    };
    focusStart: string;
    focusStop: string;
    focusActive: (countdown: string) => string;
    breakIn: (countdown: string) => string;
    breakDueShort: string;
    relaxShort: string;
    sizeLabel: string;
    openDashboardBtn: string;
    dragHint: string;
    mascotAria: string;
    mascotHint: string;
    hideTooltip: string;
    soundOn: string;
    soundMuted: string;
    ambientLabel: string;
    ambientPlay: string;
    ambientPause: string;
    companion: {
      coffeeBtn: string;
      coffeeAria: string;
      patBtn: string;
      patAria: string;
      checkInBtn: string;
      checkInAria: string;
      breatheBtn: string;
      rainBtn: string;
      stopBreathe: string;
      testVoice: string;
      bondHeading: string;
      mascotNameLabel: string;
      nicknameLabel: string;
      dayStats: (days: number, coffees: number) => string;
      ranks: Record<BondRankId, string>;
      moodPrompt: (nick: string) => string;
      moods: {
        gaspol: { label: string; reply: (nick: string) => string };
        mumet: { label: string; reply: (nick: string) => string };
        ngantuk: { label: string; reply: (nick: string) => string };
      };
      reactions: {
        coffee: (nick: string, count: number) => string;
        pat: (nick: string) => string;
        welcomeBack: (nick: string) => string;
        chargerIn: (nick: string) => string;
        chargerOut: (nick: string) => string;
        focusDone: (nick: string) => string;
        rankUp: (rank: string, nick: string) => string;
      };
      breathing: {
        in: string;
        hold: string;
        out: string;
        done: (nick: string) => string;
      };
    };
    mascotPokes: {
      celebrate: string;
      love: string;
      cool: string;
      wink: string;
      annoyed: string[];
    };
    verdicts: {
      chill: { badge: string; line: string };
      warm: { badge: string; line: string };
      focus: { badge: string; line: string };
      breakDue: { badge: string; line: string };
      cpuHigh: { badge: string; line: string };
      ramHigh: { badge: string; line: string };
      hot: { badge: string; line: string };
      batteryLow: { badge: string; line: string };
      pending: { badge: string; line: string };
    };
    quips: {
      cpuChill: string;
      cpuNormal: string;
      cpuBusy: string;
      cpuOvertime: string;
      ramRoomy: string;
      ramSafe: string;
      ramTight: string;
      ramGasping: string;
      netFast: string;
      netOnline: string;
      netQuiet: string;
      diskRoomy: string;
      diskFilling: string;
      diskPacked: string;
      tempCool: string;
      tempWarm: string;
      tempHot: string;
      tempLava: string;
      fanFast: (rpm: number) => string;
      batCharging: string;
      batFull: string;
      batGood: string;
      batMid: string;
      batLow: string;
    };
  };
  overview: {
    heading: string;
    subtitle: string;
    sectionTitle: string;
    sectionSubtitle: string;
    lastSample: (time: string) => string;
    awaitingFirstSample: string;
    pendingLabel: string;
    pendingHint: string;
    pendingSystemHint: string;
    historyBuilds: (label: string) => string;
    usageHistory: string;
    downloadHistory: string;
    uploadHistory: string;
    hottestHistory: string;
    seriesNote: string;
    cards: {
      cpu: string;
      memory: string;
      storage: string;
      battery: string;
      network: string;
      temperature: string;
      gpu: string;
      device: string;
      processes: string;
    };
    batteryStates: {
      charging: string;
      discharging: string;
      full: string;
      not_charging: string;
      unknown: string;
    };
    details: {
      mhz: (mhz: string) => string;
      cores: (count: number) => string;
      freqUnavailable: (reason: string) => string;
      usedOfTotal: (used: string, total: string) => string;
      swap: (used: string, total: string) => string;
      memoryUnavailable: string;
      freeSpace: (free: string) => string;
      storageUnavailable: string;
      sessionTraffic: (rx: string, tx: string) => string;
      activeInterfaces: (up: number, total: number) => string;
      interfacesUnavailable: (reason: string) => string;
      fanRpm: (rpm: number) => string;
      fanUnavailable: (reason: string) => string;
      sensorCount: (count: number) => string;
      gpuTempUnavailable: (reason: string) => string;
      batteryStateUnavailable: (reason: string) => string;
      healthPct: (pct: string) => string;
      cycles: (count: number) => string;
      os: string;
      kernel: string;
      processor: string;
      logicalCores: string;
      uptime: string;
    };
    processes: {
      shownOf: (shown: number, total: number) => string;
      pendingHint: string;
      emptyList: string;
      caption: string;
      colProcess: string;
      colPid: string;
      colCpu: string;
      colMemory: string;
    };
  };
  health: {
    heading: string;
    loading: string;
    retry: string;
    scoreSummary: (category: string, count: number) => string;
    coverageLine: (coveragePct: number, ruleset: number, time?: string) => string;
    criticalNotice: string;
    breakdownToggle: string;
    breakdownAria: string;
    readingLabel: string;
    subscoreLabel: string;
    weightLabel: (effective: number, base: number) => string;
    contributionLabel: string;
    unavailablePrefix: (reason: string) => string;
    categories: Record<Category, string>;
    dimensions: Record<DimensionId, string>;
    severities: Record<Severity, string>;
    insufficientUnavailable: string;
    insufficientCoverage: (coveragePct: number) => string;
    disclaimer: string;
    insightsOverviewTitle: string;
    insightsWellbeingTitle: string;
    insightsLoading: string;
    insightsError: string;
    insightsWaiting: string;
    insightsEmpty: string;
    insightsWellbeingEmpty: string;
    insightsInformationalNote: string;
    recommendations: Record<
      string,
      {
        title: string;
        suggestion: string;
      }
    >;
  };
  wellbeing: {
    eyebrow: string;
    heading: string;
    subtitle: string;
    trackingOffNotice: string;
    dismissError: string;
    states: Record<WellbeingState, string>;
    screenTimeHeading: string;
    ofTarget: (target: string) => string;
    targetReached: string;
    inProgress: string;
    activeTile: string;
    idleTile: string;
    lockedTile: string;
    breaksTile: string;
    inRelaxDetail: (time: string) => string;
    dailyTargetLabel: string;
    dailyTargetProgressAria: string;
    dailyTargetDesc: string;
    focusHeading: string;
    focusSubtitle: string;
    focusStartedAt: (time: string, totalToday: string) => string;
    focusToday: (totalToday: string) => string;
    focusStart: string;
    focusStop: string;
    breakHeading: string;
    breakSubtitle: (intervalMin: number, durationMin: number) => string;
    breakReady: string;
    snoozedUntil: (time: string) => string;
    nextReminderIn: (countdown: string) => string;
    startBreak: string;
    remindersDisabledNote: string;
    snoozeBtn: string;
    dismissBtn: string;
    hourlyHeading: string;
    hourlySubtitle: string;
    hourlyEmpty: string;
    hourlyAria: string;
    weeklyHeading: string;
    weeklySubtitle: (active: string, focus: string, breaks: number) => string;
    weeklyEmpty: string;
    weeklyTargetLine: (target: string) => string;
    legendActive: string;
    legendFocus: string;
    legendTarget: string;
    legendIdle: string;
    legendLocked: string;
    notificationsHeading: string;
    notificationsEmpty: string;
    notificationKinds: Record<NotificationKind, string>;
    notificationActions: Record<NotificationAction, string>;
    breakSources: Record<BreakSource, string>;
    breakStatuses: Record<BreakStatus, string>;
    deleteHistoryBtn: string;
    deleteConfirmTitle: string;
    deleteConfirmBody: string;
    deleteConfirmBtn: string;
    cancelBtn: string;
    unitMin: string;
  };
  relax: {
    eyebrow: string;
    heading: string;
    escHint: string;
    exitRelax: string;
    returnDesktop: string;
    dismissError: string;
    preparing: string;
    noSessionError: string;
    statusComplete: string;
    statusPaused: string;
    statusInProgress: string;
    titleComplete: string;
    titlePaused: string;
    titleInProgress: string;
    bodyComplete: string;
    bodyPaused: string;
    bodyInProgress: string;
    resetTimer: string;
    sceneLabel: string;
    soundscapeLabel: string;
    playSound: string;
    pauseSound: string;
    volumeLabel: string;
    audioHint: string;
    scenes: Record<SceneId, { label: string; description: string }>;
    soundscapes: Record<SoundscapeId, { label: string; description: string }>;
  };
  settings: {
    languageHeading: string;
    languageDesc: string;
    languageOptions: Record<Language, { label: string; hint: string }>;
    appearanceHeading: string;
    appearanceDesc: string;
    saving: string;
    savedLocally: string;
    followSystemTitle: string;
    followSystemDesc: string;
    systemBadge: string;
    allCombinations: string;
    surfaceSummary: string;
    onLabel: string;
    offLabel: string;
    widgetHeading: string;
    displayModeLegend: string;
    displayModeOptions: Record<
      DisplayMode,
      { label: string; description: string }
    >;
    widgetWidthLabel: string;
    widgetWidthHint: (min: number, max: number) => string;
    widgetOpacityLabel: string;
    widgetOpacityHint: (min: number, max: number) => string;
    alwaysOnTopTitle: string;
    alwaysOnTopDesc: string;
    petHeading: string;
    petDesc: string;
    petEnabledTitle: string;
    petEnabledDesc: string;
    petFreeRoamingTitle: string;
    petFreeRoamingDesc: string;
    petSurprisesTitle: string;
    petSurprisesDesc: string;
    petCursorTitle: string;
    petCursorDesc: string;
    petRandomTitle: string;
    petRandomDesc: string;
    petSmartTitle: string;
    petSmartDesc: string;
    petAlwaysOnTopTitle: string;
    petAlwaysOnTopDesc: string;
    petRoamingSpeedLabel: string;
    petRoamingSpeedHint: (min: number, max: number) => string;
    petSurpriseFrequencyLabel: string;
    petSurpriseFrequencyHint: string;
    petInteractionIntensityLabel: string;
    petInteractionIntensityHint: string;
    petQuietHoursTitle: string;
    petQuietHoursDesc: string;
    petQuietStartLabel: string;
    petQuietEndLabel: string;
    petResetTitle: string;
    petResetDesc: string;
    petResetBtn: string;
    petResetDone: string;
    wellbeingHeading: string;
    wellbeingDesc: string;
    trackingTitle: string;
    trackingDesc: string;
    breakRemindersTitle: string;
    breakRemindersDesc: string;
    relaxVolumeLabel: string;
    relaxVolumeHint: string;
    wellbeingRows: {
      idleThreshold: { label: string; description: string };
      breakInterval: { label: string; description: string };
      breakDuration: { label: string; description: string };
      snooze: { label: string; description: string };
      dailyTarget: { label: string; description: string };
    };
    systemHeading: string;
    launchAtStartupTitle: string;
    launchAtStartupDesc: string;
    notificationsTitle: string;
    notificationsDesc: string;
    testNotifyHeading: string;
    testNotifyUnavailable: (reason: string) => string;
    testNotifyTitleLabel: string;
    testNotifyBodyLabel: string;
    testNotifyDefaultTitle: string;
    testNotifyDefaultBody: string;
    testNotifyBtn: string;
    testNotifySent: string;
    dataHeading: string;
    dataDesc: string;
    deleteSectionTitle: string;
    deleteScopes: {
      metrics: {
        title: string;
        desc: string;
        button: string;
        confirmLabel: string;
        question: string;
      };
      notifications: {
        title: string;
        desc: string;
        button: string;
        confirmLabel: string;
        question: string;
      };
      all: {
        title: string;
        desc: string;
        button: string;
        confirmLabel: string;
        question: string;
      };
    };
    backupTitle: string;
    backupDesc: string;
    createBackupBtn: string;
    loadingBackups: string;
    retryBackups: string;
    noBackups: string;
    restoreBtn: string;
    confirmRestoreBtn: string;
    restoreQuestion: (fileName: string) => string;
    backupCreated: (fileName: string) => string;
    backupRestored: (fileName: string) => string;
    advancedSummary: string;
    advancedHint: string;
    pollingHeading: string;
    pollingDesc: string;
    pollingRows: Record<
      | "cpuRam"
      | "network"
      | "thermal"
      | "gpu"
      | "battery"
      | "storage"
      | "system"
      | "processes",
      { label: string; description: string }
    >;
    retentionHeading: string;
    retentionDesc: string;
    retentionRows: Record<
      | "snapshots"
      | "hourly"
      | "daily"
      | "notifications"
      | "activity",
      { label: string; description: string }
    >;
    capabilitiesHeading: string;
    capabilitiesDesc: string;
    capAvailable: string;
    environmentHeading: string;
    environmentEmpty: string;
    windowPositioningLine: (supported: boolean) => string;
    quitHeading: string;
    quitDesc: string;
    quitBtn: string;
    unitSec: string;
    unitMin: string;
    unitDays: string;
  };
  toast: {
    regionAria: string;
    closeAria: string;
    startBreak: string;
    snooze: string;
    dismiss: string;
  };
  reasons: Record<UnavailabilityReason, { label: string; description: string }>;
  capabilities: Record<string, string>;
}

export const MESSAGES: Record<Language, Messages> = {
  id: {
    app: {
      tagline: "Laptop adem, kepala ikut waras.",
      loadingTitle: "blay.me",
      loadingBody:
        "Menyiapkan ruang kerjamu di laptop ini. Tenang, tidak ada koneksi ke mana-mana.",
      startingServices: "Menyalakan pemantau lokal",
      unavailableTitle: "Ruang kerja lokal belum siap",
      retry: "Coba lagi",
      invalidThemeTitle: "Data tema tidak valid",
      invalidThemeBody:
        "Tema tersimpan tidak cocok dengan tema bawaan. Kami tidak menebak-nebak warna pengganti.",
      invalidThemeAction: "Cek pengaturan database lokal",
      navWorkspace: "Menu",
      navOverview: "Ringkasan",
      navSettings: "Pengaturan",
      navWellbeing: "Keseimbangan",
      openRelax: "Mode Santai",
      showWidget: "Tampilkan widget",
      hideWidget: "Sembunyikan widget",
      minimizeToWidget: "Kecilkan ke widget",
      localOnlyBadge: "100% di laptop ini",
      localOnlyNote:
        "Tanpa akun, tanpa cloud, tanpa kirim data ke luar. Semua tersimpan lokal.",
      widgetOnTop: "di atas jendela lain",
      widgetNormal: "normal",
      displayModes: {
        floating: "Mengambang",
        tray_only: "Tray saja",
        auto_hide: "Auto-sembunyi",
      },
      storageRecovered: (detail) =>
        `Pemulihan data lokal: file database sebelumnya bermasalah dan diamankan sebagai ${detail}. Database baru yang bersih sudah dibuat tanpa menghapus file lama diam-diam.`,
      storageDegraded: (detail) =>
        `Penyimpanan sementara (memori saja): disk tidak bisa ditulis${detail ? ` (${detail})` : ""}. Aplikasi tetap jalan, tapi perubahan pengaturan tidak tersimpan setelah keluar.`,
      dismissNotice: "Tutup info penyimpanan",
      dismissError: "Tutup pesan error",
      languageLabel: "Bahasa",
    },
    widget: {
      ariaLabel: "Widget blay.me",
      dragAria: "Geser widget",
      dragTitle: "Tahan dan seret untuk memindah posisi widget",
      bodyAria: "Buka dashboard",
      bodyTitle: "Klik untuk buka dashboard · Seret untuk pindah posisi",
      pillAria: "Tampilkan widget penuh",
      pillTitle: "Klik untuk buka widget penuh · Seret untuk pindah posisi",
      expand: "Perluas ke dashboard",
      relax: "Mode Santai",
      relaxBreakDue: "Waktunya rehat — buka Mode Santai",
      options: "Atur widget",
      closeOptions: "Tutup pengaturan widget",
      hide: "Sembunyikan",
      opacity: "Transparan",
      width: "Lebar",
      sizePresetsAria: "Pilihan ukuran widget",
      presets: {
        compact: "Kecil",
        standard: "Pas",
        wide: "Lebar",
      },
      pinOnTop: "Tempel",
      pinOnTopAria: "Tempel widget di atas jendela lain",
      normalWindow: "Biasa",
      paused: "Jeda",
      pending: "Menunggu",
      notAvailable: "N/A",
      dismissError: "Tutup error widget",
      metrics: {
        screen: "Layar",
        cpu: "CPU",
        ram: "RAM",
        disk: "Disk",
        temp: "Suhu",
        battery: "Baterai",
        net: "Jaringan",
      },
      tooltips: {
        screen: "Lama layar aktif hari ini",
        cpu: "Beban prosesor saat ini",
        ram: "Pemakaian memori saat ini",
        disk: "Pemakaian penyimpanan utama",
        temp: "Suhu sensor tertinggi saat ini",
        battery: "Sisa daya baterai",
        net: "Kecepatan unduh dan unggah",
      },
      focusStart: "Fokus",
      focusStop: "Stop",
      focusActive: (countdown) => `Fokus · ${countdown}`,
      breakIn: (countdown) => `Rehat ${countdown} lagi`,
      breakDueShort: "Waktunya rehat!",
      relaxShort: "Santai",
      sizeLabel: "Ukuran kartu",
      openDashboardBtn: "Buka Dashboard",
      dragHint: "Seret bar atas untuk pindah · Klik isi untuk Dashboard",
      mascotAria: "Sapa maskot blay.me",
      mascotHint: "Klik maskot untuk interaksi · Gerakkan kursor untuk tatapan 3D",
      hideTooltip: "Kecilkan ke bar sistem (tanpa ganggu layar)",
      soundOn: "Suara maskot aktif (klik untuk bisukan)",
      soundMuted: "Suara dibisukan — aman buat meeting",
      ambientLabel: "Suara latar mini",
      ambientPlay: "Putar",
      ambientPause: "Jeda",
      companion: {
        coffeeBtn: "Kopi",
        coffeeAria: "Traktir kopi untuk maskot",
        patBtn: "Elus",
        patAria: "Elus maskot",
        checkInBtn: "Mood",
        checkInAria: "Check-in mood hari ini",
        breatheBtn: "Napas 15d",
        rainBtn: "Hujan",
        stopBreathe: "Cukup",
        testVoice: "Tes suara Blayyy!",
        bondHeading: "Rekan lembur",
        mascotNameLabel: "Nama maskot",
        nicknameLabel: "Panggilanmu",
        dayStats: (days, coffees) =>
          `Hari ke-${days} · ${coffees}x kopi hari ini`,
        ranks: {
          intern: "Anak Magang",
          desk_mate: "Teman Sebangku",
          overtime_partner: "Partner Lembur",
          work_bestie: "Sobat Kental",
          coffee_cofounder: "Co-Founder Kopi",
        },
        moodPrompt: (nick) => `Blayyy, lagi gimana hari ini, ${nick}?`,
        moods: {
          gaspol: {
            label: "Gaspol",
            reply: (nick) =>
              `Blayyy gaspolll! Kacamata on, ayo sikat kerjaan ${nick}!`,
          },
          mumet: {
            label: "Mumet",
            reply: (nick) =>
              `Huuuh, santai dulu ${nick}. Mau napas 15 detik atau nyalain hujan?`,
          },
          ngantuk: {
            label: "Ngantuk",
            reply: (nick) =>
              `Hoaaam~ minum air dulu ${nick}, jangan cuma modal kafein ya.`,
          },
        },
        reactions: {
          coffee: (nick, count) =>
            count >= 3
              ? `Blayyy kopi ke-${count}, jantung lu ikut overclock nih ${nick}!`
              : `Slurpp~ ahh! Makasih kopinya ${nick}, langsung melek!`,
          pat: (nick) =>
            `Hehe~ makasii elusannya ${nick}, kipas rasanya adem 2°C.`,
          welcomeBack: (nick) =>
            `Blayyy! Akhirnya balik, ${nick}. Gue kira lu kabur dari deadline.`,
          chargerIn: (nick) =>
            `Nyumm ⚡ listrik masuk! Nggak jadi ngetik surat resign deh, ${nick}.`,
          chargerOut: (nick) =>
            `Cabut kabel, mode nomad dimulai. Aman kok, ${nick}.`,
          focusDone: (nick) =>
            `Yesss! Fokus kelar, ${nick}! Pantas dapet peregangan 2 menit.`,
          rankUp: (rank, nick) =>
            `Blayyy naik pangkat jadi ${rank} bareng ${nick}! Yesss!`,
        },
        breathing: {
          in: "Tarik napas pelan…",
          hold: "Tahan sebentar…",
          out: "Buang semua revisi…",
          done: (nick) => `Nah gitu dong ${nick}, otak udah lebih adem kan?`,
        },
      },
      mascotPokes: {
        celebrate: "Yesss! Satu bug kelar, 47 tab masih aman terkendali.",
        love: "Makasih elusannya bos, suhu langsung adem 2°C secara mental.",
        cool: "Mode senior dev aktif. Kacamata on, deadline mundur pelan.",
        wink: "Santuy dulu, ngopi dikit biar otak nggak ikut OOM.",
        annoyed: [
          "Bang, deadline melotot malah nyolek gua terus.",
          "Gaji nggak ikut naik kalau maskot dicolek 5x.",
          "Kerja woi, bukan mainin maskot! (tapi oke sih)",
        ],
      },
      verdicts: {
        chill: {
          badge: "Santuy maksimal",
          line: "Semua komponen adem ayem. Siap maraton ngoding sambil ngopi.",
        },
        warm: {
          badge: "Mulai lembur",
          line: "Agak ngos-ngosan tapi masih nurut. Belum perlu panggil HRD.",
        },
        focus: {
          badge: "Mode kerja keras",
          line: "Lagi fokus ngejar deadline. Jangan lupa napas biar nggak ikut nge-hang.",
        },
        breakDue: {
          badge: "Butuh rehat",
          line: "Bos aja bisa cuti, masa matamu kerja rodi 24 jam? Rehat bentar yuk.",
        },
        cpuHigh: {
          badge: "Kerja rodi",
          line: "CPU ngebut lembur bagai kuda. Cek aplikasi yang cuma numpang gaya.",
        },
        ramHigh: {
          badge: "Sesak napas",
          line: "RAM penuh kayak KRL jam pulang kantor. Ikhlaskan tab minggu lalu.",
        },
        hot: {
          badge: "Berasa kompor",
          line: "Suhu naik kayak emosi pas revisi dadakan. Kasih udara dikit dong.",
        },
        batteryLow: {
          badge: "Mau resign",
          line: "Baterai udah ngetik surat resign. Colok charger sebelum kerjaan raib.",
        },
        pending: {
          badge: "Absen dulu",
          line: "Baru bangun tidur, lagi cek semua sensor di laptop kamu…",
        },
      },
      quips: {
        cpuChill: "santuy",
        cpuNormal: "kerja normal",
        cpuBusy: "lembur nih",
        cpuOvertime: "kerja rodi",
        ramRoomy: "masih lega",
        ramSafe: "masih aman",
        ramTight: "mulai sesak",
        ramGasping: "megap-megap",
        netFast: "ngebut",
        netOnline: "aman jaya",
        netQuiet: "sepi kayak grup kantor weekend",
        diskRoomy: "masih lega",
        diskFilling: "mulai padat",
        diskPacked: "hampir luber",
        tempCool: "adem ruang AC",
        tempWarm: "hangat kuku",
        tempHot: "mulai gerah",
        tempLava: "berasa kompor",
        fanFast: (rpm) => `Kipas ${rpm} RPM · ngebut lembur bagai kuda`,
        batCharging: "lagi dicas",
        batFull: "penuh, gaspol",
        batGood: "irit banget",
        batMid: "masih tahan",
        batLow: "cari colokan!",
      },
    },
    overview: {
      heading: "Kondisi laptop saat ini",
      subtitle:
        "Pantau performa laptop dan ritme kerjamu di satu tempat. Tanpa akun, tanpa cloud, tanpa drama.",
      sectionTitle: "Pembacaan sensor langsung",
      sectionSubtitle:
        "Data diambil langsung dari perangkat ini. Jika sensor belum siap tertulis Menunggu; jika memang tidak ada tertulis N/A beserta alasannya.",
      lastSample: (time) => `Pembaruan terakhir ${time}`,
      awaitingFirstSample: "Menunggu pembacaan pertama",
      pendingLabel: "Menunggu",
      pendingHint:
        "Menunggu data pertama dari perangkat. Kami tidak mengarang angka sementara.",
      pendingSystemHint: "Menunggu info perangkat pertama.",
      historyBuilds: (label) => `${label} akan terisi seiring data masuk.`,
      usageHistory: "Grafik pemakaian",
      downloadHistory: "Grafik unduh",
      uploadHistory: "Grafik unggah",
      hottestHistory: "Grafik suhu tertinggi",
      seriesNote:
        "Menyimpan 180 titik terakhir untuk CPU, memori, dan jaringan, serta 60 titik untuk suhu.",
      cards: {
        cpu: "CPU",
        memory: "Memori",
        storage: "Penyimpanan",
        battery: "Baterai",
        network: "Jaringan",
        temperature: "Suhu",
        gpu: "GPU",
        device: "Perangkat",
        processes: "Aplikasi paling sibuk",
      },
      batteryStates: {
        charging: "Sedang dicas",
        discharging: "Pakai baterai",
        full: "Penuh",
        not_charging: "Tidak mengecas",
        unknown: "Status tidak diketahui",
      },
      details: {
        mhz: (mhz) => `${mhz} MHz`,
        cores: (count) => `${count} thread`,
        freqUnavailable: (reason) => `Frekuensi: N/A (${reason})`,
        usedOfTotal: (used, total) => `${used} terpakai dari ${total}`,
        swap: (used, total) => `Swap ${used} dari ${total}`,
        memoryUnavailable: "Total dan pemakaian memori belum terbaca.",
        freeSpace: (free) => `${free} tersisa`,
        storageUnavailable: "Kapasitas penyimpanan belum terbaca.",
        sessionTraffic: (rx, tx) => `Sesi ini ↓ ${rx} · ↑ ${tx}`,
        activeInterfaces: (up, total) =>
          `${up} aktif dari ${total} antarmuka`,
        interfacesUnavailable: (reason) => `Antarmuka: N/A (${reason})`,
        fanRpm: (rpm) => `Kipas ${rpm} RPM`,
        fanUnavailable: (reason) => `Kipas: N/A (${reason})`,
        sensorCount: (count) => `${count} sensor`,
        gpuTempUnavailable: (reason) => `Suhu: N/A (${reason})`,
        batteryStateUnavailable: (reason) => `Status: N/A (${reason})`,
        healthPct: (pct) => `Kesehatan ${pct}%`,
        cycles: (count) => `${count} siklus`,
        os: "Sistem operasi",
        kernel: "Kernel",
        processor: "Prosesor",
        logicalCores: "Jumlah thread",
        uptime: "Sudah menyala",
      },
      processes: {
        shownOf: (shown, total) => `${shown} dari ${total}`,
        pendingHint:
          "Daftar aplikasi hanya dipantau saat dashboard dibuka agar tetap hemat daya.",
        emptyList: "Tidak ada proses yang terbaca saat ini.",
        caption: "Daftar aplikasi dengan pemakaian CPU tertinggi",
        colProcess: "Aplikasi",
        colPid: "PID",
        colCpu: "CPU",
        colMemory: "Memori",
      },
    },
    health: {
      heading: "Kesehatan perangkat",
      loading: "Menilai kondisi sensor untuk ringkasan kesehatan pertama…",
      retry: "Coba cek lagi",
      scoreSummary: (category, count) =>
        `Kondisi ${category.toLowerCase()} berdasarkan ${count} indikator perangkat dan ritme kerja.`,
      coverageLine: (coveragePct, ruleset, time) =>
        `Cakupan sensor ${coveragePct}% · aturan v${ruleset}${time ? ` · dicek ${time}` : ""}`,
      criticalNotice:
        "Ada indikator yang perlu perhatian serius. Cek rincian dan saran di bawah meski skor total terlihat aman.",
      breakdownToggle: "Lihat rincian penilaian",
      breakdownAria: "Rincian skor kesehatan",
      readingLabel: "Terbaca",
      subscoreLabel: "Nilai",
      weightLabel: (effective, base) => `Bobot ${effective} dari ${base}`,
      contributionLabel: "Kontribusi",
      unavailablePrefix: (reason) => `Tidak tersedia: ${reason}`,
      categories: {
        good: "Sehat",
        normal: "Normal",
        warning: "Mulai capek",
        critical: "Perlu perhatian",
        unavailable: "Tidak terbaca",
        insufficient: "Data belum cukup",
      },
      dimensions: {
        cpu: "CPU",
        ram: "Memori",
        thermal: "Suhu",
        storage: "Penyimpanan",
        battery: "Baterai",
        wellbeing: "Keseimbangan",
      },
      severities: {
        info: "Info",
        warning: "Peringatan",
        critical: "Serius",
      },
      insufficientUnavailable:
        "Belum ada sensor yang terbaca. Kami tidak mengarang skor dari data kosong.",
      insufficientCoverage: (coveragePct) =>
        `Baru ${coveragePct}% indikator yang terbaca (butuh minimal 60% termasuk CPU, memori, dan penyimpanan untuk menghitung skor).`,
      disclaimer: "Sekadar gambaran — bukan alat diagnosis teknisi",
      insightsOverviewTitle: "Catatan & saran",
      insightsWellbeingTitle: "Catatan keseimbangan",
      insightsLoading: "Menunggu hasil evaluasi kesehatan lokal…",
      insightsError: "Saran belum tersedia sampai evaluasi kesehatan berhasil.",
      insightsWaiting: "Saran akan muncul setelah data sensor dievaluasi.",
      insightsEmpty: "Aman terkendali. Belum ada saran khusus saat ini.",
      insightsWellbeingEmpty:
        "Ritme kerjamu masih aman. Belum ada pengingat khusus saat ini.",
      insightsInformationalNote:
        "Sekadar pengingat saja. Tidak ada aplikasi atau pengaturan yang ditutup otomatis.",
      recommendations: {
        cpu_sustained_high: {
          title: "CPU lagi kerja rodi",
          suggestion:
            "Cek aplikasi apa yang paling rakus di daftar proses, lalu tutup yang cuma jadi pajangan.",
        },
        ram_dominant_process: {
          title: "RAM mulai sesak napas",
          suggestion:
            "Tab browser yang dibuka sejak minggu lalu mungkin sudah saatnya diikhlaskan biar laptop bisa bernapas.",
        },
        thermal_high: {
          title: "Laptop berasa kompor",
          suggestion:
            "Istirahatkan sebentar dan pastikan lubang udaranya tidak ketutup bantal, selimut, atau pangkuan.",
        },
        storage_near_full: {
          title: "Penyimpanan hampir luber",
          suggestion:
            "Cek folder Download atau file besar lama lalu hapus manual. Kami tidak menghapus apa pun otomatis.",
        },
        battery_info: {
          title: "Catatan soal baterai",
          suggestion:
            "Pakai saja senyamanmu; blay.me tidak mengutak-atik pengaturan cas otomatis.",
        },
        wellbeing_break_due: {
          title: "Mata butuh istirahat",
          suggestion:
            "Udah lewat jadwal rehat nih. Buka Mode Santai bentar biar fokus tidak ikut nge-lag.",
        },
      },
    },
    wellbeing: {
      eyebrow: "Keseimbangan layar",
      heading: "Ritme kerjamu hari ini",
      subtitle:
        "Menghitung waktu aktif saja saat laptop terbuka dan tidak tidur. Semua data tinggal di perangkatmu.",
      trackingOffNotice:
        "Pencatatan aktivitas sedang dimatikan. Penghitung waktu layar dijeda, tapi catatan lama tetap aman di sini.",
      dismissError: "Tutup error wellbeing",
      states: {
        initializing: "Menyiapkan",
        active: "Aktif",
        idle: "Diam",
        locked: "Terkunci",
        asleep: "Tidur",
        paused: "Dijeda",
      },
      screenTimeHeading: "Waktu layar hari ini",
      ofTarget: (target) => `dari target ${target}`,
      targetReached: "Target tercapai",
      inProgress: "Berjalan",
      activeTile: "Aktif",
      idleTile: "Diam",
      lockedTile: "Terkunci",
      breaksTile: "Rehat",
      inRelaxDetail: (time) => `${time} di Mode Santai`,
      dailyTargetLabel: "Target aktif harian",
      dailyTargetProgressAria: "Kemajuan target aktif harian",
      dailyTargetDesc: "Batas patokan di bilah kemajuan",
      focusHeading: "Sesi fokus",
      focusSubtitle:
        "Hanya menghitung waktu aktif. Mode fokus tidak memaksa layar tetap menyala.",
      focusStartedAt: (time, totalToday) =>
        `Mulai ${time} · ${totalToday} fokus hari ini`,
      focusToday: (totalToday) => `${totalToday} fokus hari ini`,
      focusStart: "Mulai fokus",
      focusStop: "Selesai fokus",
      breakHeading: "Jadwal istirahat",
      breakSubtitle: (intervalMin, durationMin) =>
        `Pengingat tiap ${intervalMin} menit aktif · durasi rehat ${durationMin} menit`,
      breakReady: "Waktunya rehat",
      snoozedUntil: (time) => `Ditunda sampai ${time}`,
      nextReminderIn: (countdown) => `Pengingat berikutnya ${countdown}`,
      startBreak: "Mulai rehat",
      remindersDisabledNote:
        "Pengingat istirahat sedang dimatikan di Pengaturan. Kamu tetap bisa mulai rehat kapan saja.",
      snoozeBtn: "Tunda bentar",
      dismissBtn: "Lewati",
      hourlyHeading: "Aktivitas per jam hari ini",
      hourlySubtitle: "Perbandingan waktu aktif, diam, dan layar terkunci.",
      hourlyEmpty: "Belum ada aktivitas tercatat hari ini.",
      hourlyAria: "Grafik aktivitas per jam hari ini",
      weeklyHeading: "7 hari terakhir",
      weeklySubtitle: (active, focus, breaks) =>
        `${active} aktif · ${focus} fokus · ${breaks}x rehat`,
      weeklyEmpty:
        "Statistik mingguan akan muncul setelah ringkasan harian tersimpan.",
      weeklyTargetLine: (target) => `Target ${target}`,
      legendActive: "Aktif",
      legendFocus: "Fokus",
      legendTarget: "Target harian",
      legendIdle: "Diam",
      legendLocked: "Terkunci",
      notificationsHeading: "Riwayat pengingat",
      notificationsEmpty:
        "Belum ada riwayat pengingat. Pengingat, tunda, dan aksi lain tercatat lokal saat terjadi.",
      notificationKinds: {
        break: "Pengingat istirahat",
        thermal: "Suhu tinggi",
        storage: "Penyimpanan penuh",
        battery: "Baterai",
        system: "Sistem",
        weather: "Cuaca",
        prayer: "Jadwal salat",
        reminder: "Pengingat harian",
        developer: "Developer",
        focus: "Sesi fokus",
      },
      notificationActions: {
        shown: "Ditampilkan",
        snoozed: "Ditunda",
        opened_relax: "Buka Mode Santai",
        dismissed: "Ditutup",
      },
      breakSources: {
        reminder: "Dari pengingat",
        manual: "Istirahat manual",
      },
      breakStatuses: {
        in_progress: "Berlangsung",
        completed: "Selesai",
        skipped: "Dilewati",
        snoozed: "Ditunda",
        interrupted: "Terputus",
      },
      deleteHistoryBtn: "Hapus riwayat layar",
      deleteConfirmTitle: "Hapus semua catatan layar?",
      deleteConfirmBody:
        "Ini menghapus sesi aktivitas, rehat, fokus, statistik harian, dan riwayat pengingat. Pengaturan & tema tetap aman.",
      deleteConfirmBtn: "Ya, hapus riwayat",
      cancelBtn: "Batal",
      unitMin: "mnt",
    },
    relax: {
      eyebrow: "Mode Santai",
      heading: "Rebahan mata sebentar",
      escHint: "untuk keluar",
      exitRelax: "Keluar Mode Santai",
      returnDesktop: "Kembali kerja",
      dismissError: "Tutup error Mode Santai",
      preparing: "Menyiapkan waktu istirahatmu…",
      noSessionError: "Sesi istirahat belum bisa dimulai.",
      statusComplete: "Istirahat selesai",
      statusPaused: "Timer dijeda",
      statusInProgress: "Lagi istirahat",
      titleComplete: "Mantap, waktu rehat tercatat",
      titlePaused: "Timer dijeda saat laptop tidur",
      titleInProgress: "Lepasin dulu mouse-nya",
      bodyComplete:
        "Sesi istirahatmu tersimpan lokal. Balik ke kerjaan kapan pun kamu siap.",
      bodyPaused:
        "Hitungan mundur otomatis lanjut begitu laptop bangun dan jendela ini terlihat lagi.",
      bodyInProgress:
        "Tab yang 47 biji itu tidak akan kabur dalam 5 menit. Minum air dulu atau lihat jauh ke luar.",
      resetTimer: "Ulangi timer",
      sceneLabel: "Pemandangan",
      soundscapeLabel: "Suara latar",
      playSound: "Putar suara",
      pauseSound: "Jeda suara",
      volumeLabel: "Volume suara",
      audioHint:
        "Suara baru menyala setelah kamu klik Putar. Volume tersimpan lokal.",
      scenes: {
        forest: { label: "Hutan", description: "Siluet pinus dan kabut tenang" },
        mountain: { label: "Gunung", description: "Punggung bukit yang adem" },
        ocean: { label: "Laut", description: "Ombak pelan di tepi pantai" },
        rain: { label: "Hujan", description: "Mendung dan rintik hujan" },
        lake: { label: "Danau", description: "Air tenang menjelang senja" },
      },
      soundscapes: {
        "lofi-chords": {
          label: "Kord Lo-fi Hangat",
          description: "Alunan piano Rhodes, beat lo-fi santai, dan vinyl halus.",
        },
        "forest-rain": {
          label: "Hujan Hutan",
          description: "Suara rintik hujan yang stabil.",
        },
        "ocean-waves": {
          label: "Debur Ombak",
          description: "Suara ombak datang dan pergi perlahan.",
        },
        "lake-breeze": {
          label: "Angin Danau",
          description: "Desir angin sejuk di tepi air.",
        },
      },
    },
    settings: {
      languageHeading: "Bahasa / Language",
      languageDesc:
        "Berlaku langsung untuk dashboard, widget, Mode Santai, menu tray, dan pengingat istirahat.",
      languageOptions: {
        id: { label: "Bahasa Indonesia", hint: "Santai, akrab, sedikit satir" },
        en: { label: "English", hint: "Friendly, casual, mildly witty" },
      },
      appearanceHeading: "Tampilan",
      appearanceDesc:
        "Ganti warna dan gaya permukaan sesuai selera. Perubahan langsung berlaku dan tersimpan di perangkat.",
      saving: "Menyimpan",
      savedLocally: "Tersimpan lokal",
      followSystemTitle: "Ikuti tema sistem",
      followSystemDesc:
        "Otomatis pakai Dark Glass saat OS mode gelap, dan Light Glass saat OS mode terang.",
      systemBadge: "Sistem",
      allCombinations: "Semua 12 tema · warna × gaya",
      surfaceSummary: "Glass · Flat · Clay",
      onLabel: "Aktif",
      offLabel: "Mati",
      widgetHeading: "Widget & mode tampil",
      displayModeLegend: "Cara widget tampil",
      displayModeOptions: {
        floating: {
          label: "Mengambang",
          description:
            "Widget selalu siap di layar. Otomatis sembunyi saat kamu membuka dashboard atau Mode Santai.",
        },
        tray_only: {
          label: "Tray saja",
          description:
            "Widget sembunyi di background sampai kamu membukanya lagi lewat tray atau tombol di dashboard.",
        },
        auto_hide: {
          label: "Auto-sembunyi",
          description:
            "Menyembunyikan widget saat ada aplikasi layar penuh (misal nonton film atau main game).",
        },
      },
      widgetWidthLabel: "Lebar widget",
      widgetWidthHint: (min, max) => `Ukuran lebar antara ${min}–${max} px.`,
      widgetOpacityLabel: "Transparansi widget",
      widgetOpacityHint: (min, max) =>
        `${min}–${max}%. Atur seberapa tembus pandang widget di layar.`,
      alwaysOnTopTitle: "Tempel widget di atas jendela lain",
      alwaysOnTopDesc:
        "Di beberapa sistem desktop (seperti Wayland), posisi atas tetap diatur oleh sistem jendela.",
      petHeading: "Maskot desktop",
      petDesc:
        "Maskot kecil yang hidup di jendela transparan sendiri, terpisah dari widget. Bisa dimatikan kapan saja tanpa mengganggu aplikasi lain.",
      petEnabledTitle: "Aktifkan maskot desktop",
      petEnabledDesc:
        "Tampilkan maskot melayang di atas desktop. Saat dimatikan, semua perilaku maskot berhenti.",
      petFreeRoamingTitle: "Jalan-jalan bebas",
      petFreeRoamingDesc:
        "Maskot boleh berjalan, duduk, meregangkan badan, dan pindah posisi di dalam batas layar.",
      petSurprisesTitle: "Kejutan pinggir layar",
      petSurprisesDesc:
        "Sesekali maskot mengintip dari tepi layar lalu kembali ke aktivitas sebelumnya.",
      petCursorTitle: "Interaksi kursor",
      petCursorDesc:
        "Mata dan kepala mengikuti kursor. Klik untuk memantul, elus untuk sayang, klik dua kali untuk membuka dashboard.",
      petRandomTitle: "Perilaku acak",
      petRandomDesc:
        "Animasi kecil spontan seperti bermain antena, menggeliat, atau melirik sekitar.",
      petSmartTitle: "Reaksi pintar",
      petSmartDesc:
        "Maskot menanggapi beban CPU, RAM, baterai, cuaca hujan, dan sesi fokus dengan ekspresi halus. Memakai ambang dan jeda agar tidak rewel.",
      petAlwaysOnTopTitle: "Maskot selalu di atas",
      petAlwaysOnTopDesc:
        "Tetap terlihat di atas jendela lain. Di Wayland pengaturan ini mengikuti sistem jendela.",
      petRoamingSpeedLabel: "Kecepatan jalan-jalan",
      petRoamingSpeedHint: (min, max) =>
        `${min}–${max}× kecepatan jelajah maskot di layar.`,
      petSurpriseFrequencyLabel: "Frekuensi kejutan",
      petSurpriseFrequencyHint:
        "Seberapa sering maskot mengintip dari tepi layar saat santai.",
      petInteractionIntensityLabel: "Intensitas interaksi",
      petInteractionIntensityHint:
        "Seberapa ekspresif reaksi maskot terhadap kursor, sentuhan, dan kejutan.",
      petQuietHoursTitle: "Jam tenang",
      petQuietHoursDesc:
        "Selama jam ini maskot tetap terlihat tetapi menahan diri dari jalan-jalan dan kejutan.",
      petQuietStartLabel: "Mulai",
      petQuietEndLabel: "Selesai",
      petResetTitle: "Kembalikan posisi maskot",
      petResetDesc:
        "Pindahkan maskot kembali ke pojok kanan bawah layar utama.",
      petResetBtn: "Reset posisi maskot",
      petResetDone: "Posisi maskot dikembalikan.",
      wellbeingHeading: "Istirahat & fokus",
      wellbeingDesc:
        "Mendeteksi aktivitas lewat API bawaan sistem tanpa merekam ketikan atau layar. Mematikan fitur ini langsung menghentikan pencatatan baru.",
      trackingTitle: "Catat waktu layar",
      trackingDesc:
        "Jika dimatikan, durasi layar aktif berhenti bertambah dan data baru tidak ditulis.",
      breakRemindersTitle: "Pengingat istirahat",
      breakRemindersDesc:
        "Kirim pengingat saat waktu aktif mencapai batas interval istirahat.",
      relaxVolumeLabel: "Volume suara Mode Santai",
      relaxVolumeHint: "Tersimpan lokal untuk suara latar Mode Santai.",
      wellbeingRows: {
        idleThreshold: {
          label: "Batas dianggap diam",
          description: "Berhenti menghitung aktif setelah tidak ada input selama ini",
        },
        breakInterval: {
          label: "Jeda antar pengingat",
          description: "Total waktu aktif sebelum diingatkan untuk rehat",
        },
        breakDuration: {
          label: "Durasi istirahat",
          description: "Lama hitungan mundur default di Mode Santai",
        },
        snooze: {
          label: "Durasi tunda (snooze)",
          description: "Jeda sebelum diingatkan lagi setelah klik Tunda",
        },
        dailyTarget: {
          label: "Target aktif harian",
          description: "Patokan pada bilah kemajuan Keseimbangan",
        },
      },
      systemHeading: "Notifikasi & startup",
      launchAtStartupTitle: "Buka otomatis saat laptop menyala",
      launchAtStartupDesc:
        "Menjalankan blay.me di latar belakang saat login. Bawaannya mati.",
      notificationsTitle: "Notifikasi desktop",
      notificationsDesc:
        "Izinkan pengingat istirahat dan peringatan suhu/penyimpanan tampil sebagai notifikasi sistem.",
      testNotifyHeading: "Coba kirim notifikasi tes",
      testNotifyUnavailable: (reason) =>
        `Status izin saat ini: ${reason}. Kamu tetap bisa coba kirim tes.`,
      testNotifyTitleLabel: "Judul",
      testNotifyBodyLabel: "Isi pesan",
      testNotifyDefaultTitle: "Tes dari blay.me",
      testNotifyDefaultBody: "Mantap, notifikasi lokal berjalan normal di laptop ini.",
      testNotifyBtn: "Kirim tes notifikasi",
      testNotifySent: "Notifikasi tes terkirim.",
      dataHeading: "Data & backup",
      dataDesc:
        "Hapus catatan lokal atau buat cadangan database. Tidak ada data yang dikirim ke internet dan tidak ada penghapusan tanpa konfirmasi.",
      deleteSectionTitle: "Hapus riwayat",
      deleteScopes: {
        metrics: {
          title: "Riwayat performa",
          desc: "Rekaman sensor per menit, per jam, dan rata-rata kesehatan.",
          button: "Hapus riwayat performa",
          confirmLabel: "Konfirmasi hapus performa",
          question:
            "Hapus rekaman sensor per menit, per jam, dan riwayat metrik kesehatan? Catatan waktu layar, pengaturan, dan tema tetap aman.",
        },
        notifications: {
          title: "Riwayat notifikasi",
          desc: "Hanya catatan waktu dan jenis pengingat — bukan isi teksnya.",
          button: "Hapus riwayat notifikasi",
          confirmLabel: "Konfirmasi hapus notifikasi",
          question:
            "Hapus semua catatan riwayat pengingat? Pengaturan tetap aman.",
        },
        all: {
          title: "Semua riwayat lokal",
          desc: "Performa, statistik harian, sesi aktivitas/fokus/rehat, dan notifikasi.",
          button: "Hapus semua riwayat",
          confirmLabel: "Konfirmasi hapus semua",
          question:
            "Hapus semua riwayat lokal (performa, waktu layar, fokus, rehat, dan notifikasi)? Pengaturan dan tema tetap aman.",
        },
      },
      backupTitle: "Cadangkan & pulihkan (Backup)",
      backupDesc:
        "Dicek integritasnya sebelum dipulihkan. Hingga 7 backup terbaru disimpan otomatis.",
      createBackupBtn: "Buat backup sekarang",
      loadingBackups: "Memuat daftar backup lokal…",
      retryBackups: "Muat ulang daftar backup",
      noBackups:
        "Belum ada backup lokal. Buat satu untuk menyimpan salinan database saat ini.",
      restoreBtn: "Pulihkan",
      confirmRestoreBtn: "Ya, pulihkan backup ini",
      restoreQuestion: (fileName) =>
        `Pulihkan ${fileName} dan ganti data lokal saat ini? Pengaturan dan tema akan dimuat ulang dari backup.`,
      backupCreated: (fileName) => `Backup dibuat: ${fileName}`,
      backupRestored: (fileName) =>
        `${fileName} berhasil dipulihkan. Pengaturan dan tema sudah dimuat ulang.`,
      advancedSummary: "Pengaturan lanjutan (interval, retensi, info sistem)",
      advancedHint: "Untuk yang ingin mengatur detail teknis",
      pollingHeading: "Interval pembacaan sensor",
      pollingDesc:
        "Saat semua jendela ditutup, aplikasi otomatis melambatkan pembacaan (CPU/RAM 30 dtk, Disk/Sistem 300 dtk) agar super ringan.",
      pollingRows: {
        cpuRam: { label: "CPU dan memori", description: "Jeda baca saat terlihat" },
        network: { label: "Jaringan", description: "Jeda baca saat terlihat" },
        thermal: { label: "Suhu & kipas", description: "Jeda baca saat terlihat" },
        gpu: { label: "GPU", description: "Jeda baca saat terlihat" },
        battery: { label: "Baterai", description: "Jeda baca saat terlihat" },
        storage: { label: "Penyimpanan", description: "Jeda baca saat terlihat" },
        system: { label: "Info perangkat", description: "Jeda baca saat terlihat" },
        processes: {
          label: "Daftar aplikasi",
          description: "Hanya dibaca saat dashboard dibuka",
        },
      },
      retentionHeading: "Lama penyimpanan riwayat",
      retentionDesc:
        "Data kedaluwarsa dibersihkan saat startup dan tiap 6 jam. Semua tetap di perangkat ini.",
      retentionRows: {
        snapshots: {
          label: "Rekaman per menit",
          description: "Detail pembacaan per menit",
        },
        hourly: {
          label: "Ringkasan per jam",
          description: "Riwayat agregat per jam",
        },
        daily: {
          label: "Ringkasan harian",
          description: "Riwayat jangka panjang harian",
        },
        notifications: {
          label: "Riwayat notifikasi",
          description: "Catatan waktu dan aksi pengingat",
        },
        activity: {
          label: "Sesi aktivitas",
          description: "Segmen sesi waktu layar & fokus",
        },
      },
      capabilitiesHeading: "Kemampuan perangkat ini",
      capabilitiesDesc:
        "Sensor yang dilaporkan tersedia di sesi ini. Yang tidak ada selalu tampil N/A dengan alasan jujur.",
      capAvailable: "Tersedia",
      environmentHeading: "Lingkungan sistem",
      environmentEmpty: "Tidak ada catatan khusus untuk sesi ini.",
      windowPositioningLine: (supported) =>
        `Pengaturan posisi jendela: ${supported ? "didukung" : "diatur oleh sistem desktop (compositor)"}.`,
      quitHeading: "Keluar aplikasi",
      quitDesc:
        "Menutup jendela dashboard hanya menyembunyikannya ke widget/tray. Klik tombol di bawah untuk menghentikan blay.me sepenuhnya.",
      quitBtn: "Keluar blay.me",
      unitSec: "dtk",
      unitMin: "mnt",
      unitDays: "hari",
    },
    toast: {
      regionAria: "Pengingat",
      closeAria: "Tutup pengingat",
      startBreak: "Mulai rehat",
      snooze: "Tunda bentar",
      dismiss: "Nanti aja",
    },
    reasons: {
      no_hardware: {
        label: "Tidak ada hardware",
        description: "Perangkat ini tidak memiliki sensor tersebut.",
      },
      not_supported: {
        label: "Tidak didukung",
        description: "Sistem atau sesi desktop ini tidak membuka data sensor ini.",
      },
      permission_denied: {
        label: "Izin ditolak",
        description: "Sistem operasi menolak akses ke sensor ini.",
      },
      read_failed: {
        label: "Gagal dibaca",
        description: "Sensor sedang tidak bisa dibaca saat ini.",
      },
      not_implemented_on_os: {
        label: "Belum tersedia di OS ini",
        description: "Pembacaan sensor ini belum tersedia untuk OS ini.",
      },
      unknown: {
        label: "Tidak diketahui",
        description: "Sensor tidak tersedia karena alasan yang belum diketahui.",
      },
    },
    capabilities: {
      cpu_usage: "Pemakaian CPU",
      memory: "Memori (RAM)",
      swap: "Memori Swap",
      cpu_frequency: "Kecepatan CPU",
      gpu: "GPU",
      thermal: "Sensor suhu",
      fan: "Kecepatan kipas",
      storage: "Penyimpanan",
      battery: "Baterai",
      battery_health: "Kesehatan baterai",
      network: "Kecepatan jaringan",
      processes: "Daftar aplikasi",
      uptime: "Waktu menyala",
      idle_detection: "Deteksi diam (idle)",
      lock_detection: "Deteksi layar terkunci",
      suspend_detection: "Deteksi laptop tidur",
      foreground_fullscreen: "Deteksi layar penuh",
      dnd: "Deteksi Jangan Ganggu (DND)",
      notifications: "Notifikasi desktop",
      autostart: "Jalan saat startup",
      tray: "Ikon tray",
      transparency: "Transparansi jendela",
      window_positioning: "Posisi jendela",
    },
  },
  en: {
    app: {
      tagline: "Your laptop, minus the guesswork.",
      loadingTitle: "blay.me",
      loadingBody: "Opening your local workspace. No internet connection used.",
      startingServices: "Starting local monitor",
      unavailableTitle: "Local workspace unavailable",
      retry: "Try again",
      invalidThemeTitle: "Invalid theme data",
      invalidThemeBody:
        "The saved theme doesn't match any built-in theme. No fallback colors were guessed.",
      invalidThemeAction: "Check local database settings",
      navWorkspace: "Menu",
      navOverview: "Overview",
      navSettings: "Settings",
      navWellbeing: "Wellbeing",
      openRelax: "Relax mode",
      showWidget: "Show widget",
      hideWidget: "Hide widget",
      minimizeToWidget: "Minimize to widget",
      localOnlyBadge: "100% on-device",
      localOnlyNote:
        "No account, no cloud, no telemetry. Everything stays in local storage.",
      widgetOnTop: "on top",
      widgetNormal: "normal",
      displayModes: {
        floating: "Floating",
        tray_only: "Tray only",
        auto_hide: "Auto-hide",
      },
      storageRecovered: (detail) =>
        `Local database recovered: the previous SQLite file failed integrity checks and was safely quarantined as ${detail}. A clean database was created so nothing was silently deleted.`,
      storageDegraded: (detail) =>
        `Temporary memory-only mode: local disk storage isn't writable${detail ? ` (${detail})` : ""}. Everything still works, but changes won't persist after you quit.`,
      dismissNotice: "Dismiss storage notice",
      dismissError: "Dismiss error",
      languageLabel: "Language",
    },
    widget: {
      ariaLabel: "blay.me widget",
      dragAria: "Drag widget",
      dragTitle: "Click and drag to move the widget",
      bodyAria: "Open dashboard",
      bodyTitle: "Click to open dashboard · Drag to move",
      pillAria: "Show full widget",
      pillTitle: "Click to expand the widget · Drag to move",
      expand: "Expand to dashboard",
      relax: "Relax",
      relaxBreakDue: "Break due — open Relax mode",
      options: "Widget options",
      closeOptions: "Close widget options",
      hide: "Hide",
      opacity: "Opacity",
      width: "Width",
      sizePresetsAria: "Widget size presets",
      presets: {
        compact: "Small",
        standard: "Medium",
        wide: "Wide",
      },
      pinOnTop: "Pin",
      pinOnTopAria: "Keep widget on top of other windows",
      normalWindow: "Normal",
      paused: "Paused",
      pending: "Pending",
      notAvailable: "N/A",
      dismissError: "Dismiss widget error",
      metrics: {
        screen: "Screen",
        cpu: "CPU",
        ram: "RAM",
        disk: "Disk",
        temp: "Temp",
        battery: "Battery",
        net: "Network",
      },
      tooltips: {
        screen: "Active screen time today",
        cpu: "Current processor load",
        ram: "Current memory usage",
        disk: "Primary storage usage",
        temp: "Hottest readable temperature sensor",
        battery: "Battery charge level",
        net: "Download and upload rate",
      },
      focusStart: "Focus",
      focusStop: "Stop",
      focusActive: (countdown) => `Focus · ${countdown}`,
      breakIn: (countdown) => `Break in ${countdown}`,
      breakDueShort: "Break due!",
      relaxShort: "Relax",
      sizeLabel: "Card size",
      openDashboardBtn: "Open Dashboard",
      dragHint: "Drag top bar to move · Click card for Dashboard",
      mascotAria: "Poke blay.me mascot",
      mascotHint: "Click to interact · Move cursor for 3D eye-tracking",
      hideTooltip: "Minimize to system bar (out of your way)",
      soundOn: "Mascot sound on (click to mute)",
      soundMuted: "Sound muted — meeting safe",
      ambientLabel: "Mini ambient audio",
      ambientPlay: "Play",
      ambientPause: "Pause",
      companion: {
        coffeeBtn: "Coffee",
        coffeeAria: "Treat mascot to coffee",
        patBtn: "Pat",
        patAria: "Pat mascot",
        checkInBtn: "Mood",
        checkInAria: "Quick mood check-in",
        breatheBtn: "Breathe 15s",
        rainBtn: "Rain",
        stopBreathe: "Done",
        testVoice: "Test Blayyy voice!",
        bondHeading: "Desk buddy",
        mascotNameLabel: "Mascot name",
        nicknameLabel: "Call you",
        dayStats: (days, coffees) => `Day ${days} · ${coffees} coffee today`,
        ranks: {
          intern: "New Intern",
          desk_mate: "Desk Neighbor",
          overtime_partner: "Overtime Partner",
          work_bestie: "Work Bestie",
          coffee_cofounder: "Coffee Co-Founder",
        },
        moodPrompt: (nick) => `Blayyy, how's the grind going, ${nick}?`,
        moods: {
          gaspol: {
            label: "Locked in",
            reply: (nick) =>
              `Blayyy let's roll! Shades on—let's ship it, ${nick}!`,
          },
          mumet: {
            label: "Fried",
            reply: (nick) =>
              `Deep breath, ${nick}. Want a 15s breather or quick rain audio?`,
          },
          ngantuk: {
            label: "Sleepy",
            reply: (nick) =>
              `Yaaawn~ grab some water too ${nick}, not just caffeine.`,
          },
        },
        reactions: {
          coffee: (nick, count) =>
            count >= 3
              ? `Blayyy cup #${count}! Your heart's overclocking too, ${nick}!`
              : `Slurpp~ ahh! Thanks for the coffee ${nick}, wide awake now!`,
          pat: (nick) =>
            `Hehe~ thanks for the pat ${nick}, fans feel 2°C cooler already.`,
          welcomeBack: (nick) =>
            `Blayyy! Welcome back, ${nick}. Thought you escaped the deadlines.`,
          chargerIn: (nick) =>
            `Nyumm ⚡ power's back! Ripping up the resignation letter, ${nick}.`,
          chargerOut: (nick) =>
            `Unplugged—nomad mode active. Looking good, ${nick}.`,
          focusDone: (nick) =>
            `Yesss! Focus done, ${nick}! You earned a quick stretch.`,
          rankUp: (rank, nick) =>
            `Blayyy leveled up to ${rank} with ${nick}! Yesss!`,
        },
        breathing: {
          in: "Breathe in slowly…",
          hold: "Hold gently…",
          out: "Let every deadline go…",
          done: (nick) => `Much better, ${nick}. Brain cooled down a notch?`,
        },
      },
      mascotPokes: {
        celebrate: "Yesss! One bug down, 47 tabs still bravely hanging on.",
        love: "Thanks for the head pat—CPU feels 2°C cooler already.",
        cool: "Senior dev shades on. Deadlines can wait five minutes.",
        wink: "Take a sip of water before your brain throws an OOM.",
        annoyed: [
          "Deadlines are staring and you're poking the mascot?",
          "My salary doesn't go up per poke, boss.",
          "Back to shipping! (okay fine, one more poke)",
        ],
      },
      verdicts: {
        chill: {
          badge: "Peak chill",
          line: "Everything's cool and quiet. Ready for another unpaid coding marathon.",
        },
        warm: {
          badge: "Light sweat",
          line: "Working a bit hard, still clocking in. No HR ticket needed yet.",
        },
        focus: {
          badge: "Grind mode",
          line: "Deep-work streak active. Remember to blink before your eyes lag.",
        },
        breakDue: {
          badge: "Break due",
          line: "Even the office printer gets breaks. Step away for five?",
        },
        cpuHigh: {
          badge: "Overtime",
          line: "CPU pulling unpaid overtime. Check what's hogging the cores.",
        },
        ramHigh: {
          badge: "Packed RAM",
          line: "Memory tighter than rush-hour transit. Let last week's tabs go.",
        },
        hot: {
          badge: "Toasty",
          line: "Running hot enough to reheat coffee. Give the vents some air.",
        },
        batteryLow: {
          badge: "Drafting exit",
          line: "Battery is writing its resignation letter. Grab the charger.",
        },
        pending: {
          badge: "Clocking in",
          line: "Just woke up—reading your laptop's sensors now…",
        },
      },
      quips: {
        cpuChill: "chilling",
        cpuNormal: "clocking in",
        cpuBusy: "overtime",
        cpuOvertime: "maxed out",
        ramRoomy: "plenty of room",
        ramSafe: "holding up",
        ramTight: "getting cramped",
        ramGasping: "gasping",
        netFast: "cruising",
        netOnline: "online",
        netQuiet: "quiet as Slack on Sunday",
        diskRoomy: "roomy",
        diskFilling: "filling up",
        diskPacked: "almost packed",
        tempCool: "AC-chilled",
        tempWarm: "warm",
        tempHot: "getting toasty",
        tempLava: "lava mode",
        fanFast: (rpm) => `Fan ${rpm} RPM · spinning like it owes rent`,
        batCharging: "charging",
        batFull: "topped up",
        batGood: "sipping power",
        batMid: "holding steady",
        batLow: "find a plug!",
      },
    },
    overview: {
      heading: "Your laptop right now",
      subtitle:
        "Live health and screen-time rhythm, all stored locally. No accounts, no cloud, no drama.",
      sectionTitle: "Live sensor readings",
      sectionSubtitle:
        "Read directly from your device. Pending groups haven't been sampled yet; unavailable sensors show N/A with an honest reason.",
      lastSample: (time) => `Last sample ${time}`,
      awaitingFirstSample: "Awaiting first sample",
      pendingLabel: "Pending",
      pendingHint:
        "Waiting for the first reading from your device. No numbers are guessed.",
      pendingSystemHint: "Waiting for the first device sample.",
      historyBuilds: (label) => `${label} fills in as samples arrive.`,
      usageHistory: "Usage history",
      downloadHistory: "Download history",
      uploadHistory: "Upload history",
      hottestHistory: "Hottest sensor history",
      seriesNote:
        "Keeps the latest 180 samples for CPU, memory, and network, and 60 for temperature.",
      cards: {
        cpu: "CPU",
        memory: "Memory",
        storage: "Storage",
        battery: "Battery",
        network: "Network",
        temperature: "Temperature",
        gpu: "GPU",
        device: "Device",
        processes: "Top processes",
      },
      batteryStates: {
        charging: "Charging",
        discharging: "On battery",
        full: "Fully charged",
        not_charging: "Not charging",
        unknown: "State unknown",
      },
      details: {
        mhz: (mhz) => `${mhz} MHz`,
        cores: (count) => `${count} logical cores`,
        freqUnavailable: (reason) => `Frequency: N/A (${reason})`,
        usedOfTotal: (used, total) => `${used} of ${total}`,
        swap: (used, total) => `Swap ${used} of ${total}`,
        memoryUnavailable: "Installed and used memory could not both be read.",
        freeSpace: (free) => `${free} free`,
        storageUnavailable: "Storage totals could not be read.",
        sessionTraffic: (rx, tx) => `Session ↓ ${rx} · ↑ ${tx}`,
        activeInterfaces: (up, total) =>
          `${up} active of ${total} interfaces`,
        interfacesUnavailable: (reason) => `Interfaces: N/A (${reason})`,
        fanRpm: (rpm) => `Fan ${rpm} RPM`,
        fanUnavailable: (reason) => `Fan: N/A (${reason})`,
        sensorCount: (count) => `${count} sensors`,
        gpuTempUnavailable: (reason) => `Temperature: N/A (${reason})`,
        batteryStateUnavailable: (reason) => `State: N/A (${reason})`,
        healthPct: (pct) => `Health ${pct}%`,
        cycles: (count) => `${count} cycles`,
        os: "Operating system",
        kernel: "Kernel",
        processor: "Processor",
        logicalCores: "Logical cores",
        uptime: "Uptime",
      },
      processes: {
        shownOf: (shown, total) => `${shown} of ${total}`,
        pendingHint:
          "Process usage is sampled only while the dashboard is open to stay light on battery.",
        emptyList: "No running processes returned for this sample.",
        caption: "Top processes sorted by CPU usage",
        colProcess: "Process",
        colPid: "PID",
        colCpu: "CPU",
        colMemory: "Memory",
      },
    },
    health: {
      heading: "Device health",
      loading: "Checking local sensors for the first health summary…",
      retry: "Retry health check",
      scoreSummary: (category, count) =>
        `${category} overall score across ${count} device and wellbeing dimensions.`,
      coverageLine: (coveragePct, ruleset, time) =>
        `Coverage ${coveragePct}% · ruleset v${ruleset}${time ? ` · checked ${time}` : ""}`,
      criticalNotice:
        "At least one dimension needs attention. Check the details and suggestions below even if the overall score looks fine.",
      breakdownToggle: "View score breakdown",
      breakdownAria: "Health score breakdown",
      readingLabel: "Reading",
      subscoreLabel: "Sub-score",
      weightLabel: (effective, base) => `Weight ${effective} of ${base}`,
      contributionLabel: "Contribution",
      unavailablePrefix: (reason) => `Unavailable: ${reason}`,
      categories: {
        good: "Good",
        normal: "Normal",
        warning: "Getting tired",
        critical: "Needs attention",
        unavailable: "Unavailable",
        insufficient: "Insufficient data",
      },
      dimensions: {
        cpu: "CPU",
        ram: "Memory",
        thermal: "Thermal",
        storage: "Storage",
        battery: "Battery",
        wellbeing: "Wellbeing",
      },
      severities: {
        info: "Info",
        warning: "Warning",
        critical: "Critical",
      },
      insufficientUnavailable:
        "No local sensor readings are available yet. No score is guessed from missing data.",
      insufficientCoverage: (coveragePct) =>
        `Only ${coveragePct}% of weighted sensor coverage is available (at least 60%, including CPU, memory, and storage, is needed for a score).`,
      disclaimer: "Indicative — not a hardware diagnostic",
      insightsOverviewTitle: "Heads-up & tips",
      insightsWellbeingTitle: "Wellbeing heads-up",
      insightsLoading: "Waiting for the first local health check…",
      insightsError: "Insights are unavailable until the health check succeeds.",
      insightsWaiting: "Recommendations appear after sensor data is evaluated.",
      insightsEmpty: "Smooth sailing. Nothing needs your attention right now.",
      insightsWellbeingEmpty: "Your pacing looks fine. No break nagging right now.",
      insightsInformationalNote:
        "Informational only. Nothing is closed or changed on your laptop automatically.",
      recommendations: {
        cpu_sustained_high: {
          title: "CPU is working overtime",
          suggestion:
            "Check which apps are hogging the processor and close the ones just sitting around.",
        },
        ram_dominant_process: {
          title: "Memory is feeling cramped",
          suggestion:
            "Those browser tabs from last Tuesday might finally be ready to be closed.",
        },
        thermal_high: {
          title: "Laptop is running toasty",
          suggestion:
            "Give it a short breather and make sure the air vents aren't buried in a blanket.",
        },
        storage_near_full: {
          title: "Storage is nearly packed",
          suggestion:
            "Check your Downloads or old large files and clean up manually. Nothing is deleted automatically.",
        },
        battery_info: {
          title: "Battery heads-up",
          suggestion:
            "Use your laptop however you like; blay.me never overrides your charging settings.",
        },
        wellbeing_break_due: {
          title: "Time to look away",
          suggestion:
            "You're past your break interval. Open Relax mode for a bit before your focus starts lagging too.",
        },
      },
    },
    wellbeing: {
      eyebrow: "Digital wellbeing",
      heading: "Your rhythm today",
      subtitle:
        "Counts only active, unlocked, awake screen time using native OS idle detection. Everything stays on this laptop.",
      trackingOffNotice:
        "Activity tracking is off. Idle polling and new writes are paused; existing local history stays visible until you delete it.",
      dismissError: "Dismiss wellbeing error",
      states: {
        initializing: "Starting",
        active: "Active",
        idle: "Idle",
        locked: "Locked",
        asleep: "Asleep",
        paused: "Paused",
      },
      screenTimeHeading: "Screen time today",
      ofTarget: (target) => `of ${target} daily target`,
      targetReached: "Target reached",
      inProgress: "In progress",
      activeTile: "Active",
      idleTile: "Idle",
      lockedTile: "Locked",
      breaksTile: "Breaks",
      inRelaxDetail: (time) => `${time} in Relax`,
      dailyTargetLabel: "Daily active target",
      dailyTargetProgressAria: "Daily active target progress",
      dailyTargetDesc: "Goal used for the progress bar",
      focusHeading: "Focus session",
      focusSubtitle:
        "Counts Active time only. Focus never overrides sleep or power settings.",
      focusStartedAt: (time, totalToday) =>
        `Started ${time} · ${totalToday} focused today`,
      focusToday: (totalToday) => `${totalToday} focused today`,
      focusStart: "Start focus",
      focusStop: "Stop focus",
      breakHeading: "Break rhythm",
      breakSubtitle: (intervalMin, durationMin) =>
        `Reminder every ${intervalMin} min of active time · ${durationMin} min break`,
      breakReady: "Break ready",
      snoozedUntil: (time) => `Snoozed until ${time}`,
      nextReminderIn: (countdown) => `Next reminder in ${countdown}`,
      startBreak: "Start break",
      remindersDisabledNote:
        "Break reminders are turned off in Settings. You can still start a break manually anytime.",
      snoozeBtn: "Snooze",
      dismissBtn: "Dismiss",
      hourlyHeading: "Today's hourly timeline",
      hourlySubtitle: "Active, idle, and locked minutes per local hour.",
      hourlyEmpty: "No activity recorded yet today.",
      hourlyAria: "Hourly activity timeline for today",
      weeklyHeading: "Last 7 days",
      weeklySubtitle: (active, focus, breaks) =>
        `${active} active · ${focus} focus · ${breaks} breaks`,
      weeklyEmpty:
        "Weekly statistics will appear once daily rollups are written.",
      weeklyTargetLine: (target) => `Daily target ${target}`,
      legendActive: "Active",
      legendFocus: "Focus",
      legendTarget: "Daily target",
      legendIdle: "Idle",
      legendLocked: "Locked",
      notificationsHeading: "Reminder history",
      notificationsEmpty:
        "No reminder history yet. Reminders, snoozes, and dismissals are logged locally when they happen.",
      notificationKinds: {
        break: "Break reminder",
        thermal: "Thermal",
        storage: "Storage",
        battery: "Battery",
        system: "System",
        weather: "Weather",
        prayer: "Prayer schedule",
        reminder: "Daily reminder",
        developer: "Developer",
        focus: "Focus session",
      },
      notificationActions: {
        shown: "Shown",
        snoozed: "Snoozed",
        opened_relax: "Relax opened",
        dismissed: "Dismissed",
      },
      breakSources: {
        reminder: "From reminder",
        manual: "Manual break",
      },
      breakStatuses: {
        in_progress: "In progress",
        completed: "Completed",
        skipped: "Skipped",
        snoozed: "Snoozed",
        interrupted: "Interrupted",
      },
      deleteHistoryBtn: "Delete screen history",
      deleteConfirmTitle: "Delete all wellbeing history?",
      deleteConfirmBody:
        "This removes activity, break, and focus sessions, daily totals, and notification records. Settings and themes stay untouched.",
      deleteConfirmBtn: "Confirm delete",
      cancelBtn: "Cancel",
      unitMin: "min",
    },
    relax: {
      eyebrow: "Relax mode",
      heading: "Quick breather",
      escHint: "to exit",
      exitRelax: "Exit relax",
      returnDesktop: "Back to work",
      dismissError: "Dismiss Relax error",
      preparing: "Setting up your break…",
      noSessionError: "No Relax session could be started.",
      statusComplete: "Break complete",
      statusPaused: "Break paused",
      statusInProgress: "Break in progress",
      titleComplete: "Nice, break logged",
      titlePaused: "Paused while asleep",
      titleInProgress: "Hands off the mouse for a bit",
      bodyComplete:
        "This break session was saved locally. Head back whenever you're ready.",
      bodyPaused:
        "The countdown picks back up automatically once your laptop is awake and visible.",
      bodyInProgress:
        "Those 47 browser tabs will still be there in five minutes. Grab some water or look out a window.",
      resetTimer: "Reset timer",
      sceneLabel: "Scene",
      soundscapeLabel: "Soundscape",
      playSound: "Play sound",
      pauseSound: "Pause sound",
      volumeLabel: "Ambient volume",
      audioHint:
        "Audio starts only when you press Play. Volume is saved locally.",
      scenes: {
        forest: { label: "Forest", description: "Layered pines and soft mist" },
        mountain: { label: "Mountain", description: "Quiet alpine ridges" },
        ocean: { label: "Ocean", description: "Slow rolling surf" },
        rain: { label: "Rain", description: "Cloud cover and falling rain" },
        lake: { label: "Lake", description: "Still water at dusk" },
      },
      soundscapes: {
        "lofi-chords": {
          label: "Warm Lo-fi Chords",
          description: "Cozy Rhodes jazz chords, laid-back beat, and soft vinyl.",
        },
        "forest-rain": {
          label: "Forest Rain",
          description: "Steady filtered rainfall.",
        },
        "ocean-waves": {
          label: "Ocean Waves",
          description: "Deep rolling surf swell.",
        },
        "lake-breeze": {
          label: "Lake Breeze",
          description: "Soft breeze drifting across water.",
        },
      },
    },
    settings: {
      languageHeading: "Language / Bahasa",
      languageDesc:
        "Updates the dashboard, widget, Relax mode, tray menu, and break reminders right away.",
      languageOptions: {
        id: { label: "Bahasa Indonesia", hint: "Santai, akrab, sedikit satir" },
        en: { label: "English", hint: "Friendly, casual, mildly witty" },
      },
      appearanceHeading: "Appearance",
      appearanceDesc:
        "Pick colors and surface styles that fit your setup. Changes apply live and save locally.",
      saving: "Saving",
      savedLocally: "Saved locally",
      followSystemTitle: "Follow system appearance",
      followSystemDesc:
        "Uses Dark Glass when the OS prefers dark mode, and Light Glass when it prefers light.",
      systemBadge: "System",
      allCombinations: "All 12 themes · color × surface",
      surfaceSummary: "Glass · Flat · Clay",
      onLabel: "On",
      offLabel: "Off",
      widgetHeading: "Window and widget",
      displayModeLegend: "Display mode",
      displayModeOptions: {
        floating: {
          label: "Floating",
          description:
            "Keeps the widget handy on screen, and hides it automatically while Dashboard or Relax is open.",
        },
        tray_only: {
          label: "Tray only",
          description:
            "Keeps the widget tucked away until you show it from the tray menu or sidebar.",
        },
        auto_hide: {
          label: "Auto-hide",
          description:
            "Hides the widget when a fullscreen app is in front (like movies or games).",
        },
      },
      widgetWidthLabel: "Widget width",
      widgetWidthHint: (min, max) => `Width between ${min}–${max} px.`,
      widgetOpacityLabel: "Widget opacity",
      widgetOpacityHint: (min, max) =>
        `${min}–${max}%. Adjusts how see-through the widget is.`,
      alwaysOnTopTitle: "Keep widget above other windows",
      alwaysOnTopDesc:
        "Window manager support varies on Wayland and on X11 without a compositor.",
      petHeading: "Desktop mascot",
      petDesc:
        "A small living mascot in its own transparent window, independent from the widget. Turn it off any time without disturbing other apps.",
      petEnabledTitle: "Enable desktop pet",
      petEnabledDesc:
        "Shows the mascot floating on your desktop. Turning it off pauses all pet behaviour.",
      petFreeRoamingTitle: "Free roaming",
      petFreeRoamingDesc:
        "Lets the mascot walk, sit, stretch, and move around within the screen bounds.",
      petSurprisesTitle: "Screen-edge surprises",
      petSurprisesDesc:
        "Every so often the mascot peeks from a screen edge and then returns to what it was doing.",
      petCursorTitle: "Cursor interaction",
      petCursorDesc:
        "Eyes and head follow your cursor. Click for a bounce, hold to pet, double-click to open the dashboard.",
      petRandomTitle: "Random behaviours",
      petRandomDesc:
        "Spontaneous little animations like antenna play, stretching, or looking around.",
      petSmartTitle: "Smart reactions",
      petSmartDesc:
        "Subtle reactions to CPU, RAM, battery, rain, and focus sessions. Uses thresholds and cooldowns to stay unobtrusive.",
      petAlwaysOnTopTitle: "Keep mascot on top",
      petAlwaysOnTopDesc:
        "Stays above other windows. On Wayland the window manager decides placement.",
      petRoamingSpeedLabel: "Roaming speed",
      petRoamingSpeedHint: (min, max) =>
        `${min}–${max}× how briskly the mascot roams the screen.`,
      petSurpriseFrequencyLabel: "Surprise frequency",
      petSurpriseFrequencyHint:
        "How often the mascot peeks from a screen edge while relaxing.",
      petInteractionIntensityLabel: "Interaction intensity",
      petInteractionIntensityHint:
        "How expressive the mascot is toward your cursor, touch, and surprises.",
      petQuietHoursTitle: "Quiet hours",
      petQuietHoursDesc:
        "During these hours the mascot stays visible but holds back roaming and surprises.",
      petQuietStartLabel: "Start",
      petQuietEndLabel: "End",
      petResetTitle: "Reset mascot position",
      petResetDesc:
        "Bring the mascot back to the bottom-right corner of the primary display.",
      petResetBtn: "Reset mascot position",
      petResetDone: "Mascot position restored.",
      wellbeingHeading: "Digital wellbeing",
      wellbeingDesc:
        "Idle detection uses native OS APIs only—no keystrokes or screenshots. Turning this off stops new writes right away.",
      trackingTitle: "Activity tracking",
      trackingDesc:
        "Off pauses idle sampling and stops new activity or daily statistics writes.",
      breakRemindersTitle: "Break reminders",
      breakRemindersDesc:
        "Shows a native notification and in-app toast when active time hits your break interval.",
      relaxVolumeLabel: "Relax ambient volume",
      relaxVolumeHint: "Saved locally for Relax mode soundscapes.",
      wellbeingRows: {
        idleThreshold: {
          label: "Idle threshold",
          description: "Stop counting active time after this much OS idle",
        },
        breakInterval: {
          label: "Break interval",
          description: "Active time before a break reminder fires",
        },
        breakDuration: {
          label: "Break duration",
          description: "Default Relax countdown",
        },
        snooze: {
          label: "Snooze duration",
          description: "Delay before reminding again after Snooze",
        },
        dailyTarget: {
          label: "Daily active target",
          description: "Goal used by the Wellbeing progress bar",
        },
      },
      systemHeading: "Notifications & startup",
      launchAtStartupTitle: "Launch at startup",
      launchAtStartupDesc:
        "Starts blay.me quietly in the background when you log in. Off by default.",
      notificationsTitle: "Desktop notifications",
      notificationsDesc:
        "Allows local break reminders and device alerts. No remote push servers are used.",
      testNotifyHeading: "Send a local test notification",
      testNotifyUnavailable: (reason) =>
        `Reported availability: ${reason}. You can still send a test; the OS may ignore it.`,
      testNotifyTitleLabel: "Title",
      testNotifyBodyLabel: "Body",
      testNotifyDefaultTitle: "blay.me test",
      testNotifyDefaultBody: "Notifications are working locally on this device.",
      testNotifyBtn: "Send test notification",
      testNotifySent: "Test notification sent.",
      dataHeading: "Data & backups",
      dataDesc:
        "Delete local history or keep consistent manual backups. Nothing leaves this device and nothing runs without your confirmation.",
      deleteSectionTitle: "Delete history",
      deleteScopes: {
        metrics: {
          title: "Metric history",
          desc: "Minute snapshots, hourly rollups, and stored metric health averages.",
          button: "Delete metric history",
          confirmLabel: "Confirm delete metrics",
          question:
            "Delete minute snapshots, hourly rollups, and stored metric health history? Wellbeing totals, settings, and themes stay safe.",
        },
        notifications: {
          title: "Notification history",
          desc: "Delivery records only — never notification body text.",
          button: "Delete notification history",
          confirmLabel: "Confirm delete notifications",
          question:
            "Delete all notification delivery records? Your settings stay safe.",
        },
        all: {
          title: "All local history",
          desc: "Metrics, daily statistics, activity/focus/break sessions, and notifications.",
          button: "Delete all history",
          confirmLabel: "Confirm delete all",
          question:
            "Delete all local history: metrics, daily statistics, activity/focus/break sessions, and notifications? Settings and themes stay safe.",
        },
      },
      backupTitle: "Backup and restore",
      backupDesc:
        "Checked for integrity before any restore. The seven newest backups are kept.",
      createBackupBtn: "Create backup",
      loadingBackups: "Loading local backups…",
      retryBackups: "Retry backup list",
      noBackups:
        "No local backups yet. Create one to save a clean snapshot of your database.",
      restoreBtn: "Restore",
      confirmRestoreBtn: "Confirm restore",
      restoreQuestion: (fileName) =>
        `Restore ${fileName} and replace current local data? Settings and theme will reload from the backup.`,
      backupCreated: (fileName) => `Backup created: ${fileName}`,
      backupRestored: (fileName) =>
        `Restored ${fileName}. Settings and theme reloaded from the backup.`,
      advancedSummary: "Advanced settings (polling, retention, system info)",
      advancedHint: "For fine-tuning & diagnostics",
      pollingHeading: "Monitoring intervals",
      pollingDesc:
        "When no window is visible, sampling automatically slows down (CPU/RAM 30s, Disk/System 300s) to stay featherlight.",
      pollingRows: {
        cpuRam: { label: "CPU and memory", description: "Visible cadence" },
        network: { label: "Network", description: "Visible cadence" },
        thermal: { label: "Thermal", description: "Visible cadence" },
        gpu: { label: "GPU", description: "Visible cadence" },
        battery: { label: "Battery", description: "Visible cadence" },
        storage: { label: "Storage", description: "Visible cadence" },
        system: { label: "System", description: "Visible cadence" },
        processes: {
          label: "Processes",
          description: "Only sampled while dashboard is open",
        },
      },
      retentionHeading: "Local history retention",
      retentionDesc:
        "Expired rows are pruned at startup and every six hours. Nothing leaves this device.",
      retentionRows: {
        snapshots: {
          label: "Minute snapshots",
          description: "Detailed per-minute records",
        },
        hourly: {
          label: "Hourly rollups",
          description: "Aggregated hourly history",
        },
        daily: {
          label: "Daily rollups",
          description: "Long-term daily history",
        },
        notifications: {
          label: "Notification history",
          description: "Delivery records (kind, severity, action, time)",
        },
        activity: {
          label: "Activity sessions",
          description: "Digital wellbeing session segments",
        },
      },
      capabilitiesHeading: "Platform capabilities",
      capabilitiesDesc:
        "What this session reports as available. Unavailable sensors always show N/A with the reason, never zero.",
      capAvailable: "Available",
      environmentHeading: "Session environment",
      environmentEmpty: "No platform notes were reported for this session.",
      windowPositioningLine: (supported) =>
        `Window positioning: ${supported ? "supported" : "managed by your desktop compositor"}.`,
      quitHeading: "Quit application",
      quitDesc:
        "Closing the dashboard keeps blay.me running in the widget and tray. Use Quit to flush pending data and stop local services.",
      quitBtn: "Quit blay.me",
      unitSec: "s",
      unitMin: "min",
      unitDays: "days",
    },
    toast: {
      regionAria: "Reminders",
      closeAria: "Close reminder",
      startBreak: "Start break",
      snooze: "Snooze",
      dismiss: "Dismiss",
    },
    reasons: {
      no_hardware: {
        label: "No hardware",
        description: "No compatible hardware was detected on this device.",
      },
      not_supported: {
        label: "Not supported",
        description: "This platform or session does not expose this sensor.",
      },
      permission_denied: {
        label: "Permission denied",
        description: "The operating system denied access to this sensor.",
      },
      read_failed: {
        label: "Read failed",
        description: "The sensor could not be read at this time.",
      },
      not_implemented_on_os: {
        label: "Not implemented",
        description: "This sensor is not implemented for this OS yet.",
      },
      unknown: {
        label: "Unknown reason",
        description: "The sensor is unavailable for an unknown reason.",
      },
    },
    capabilities: {
      cpu_usage: "CPU usage",
      memory: "Memory",
      swap: "Swap",
      cpu_frequency: "CPU frequency",
      gpu: "GPU",
      thermal: "Temperature sensors",
      fan: "Fan speed",
      storage: "Storage",
      battery: "Battery",
      battery_health: "Battery health",
      network: "Network throughput",
      processes: "Top processes",
      uptime: "System uptime",
      idle_detection: "Idle detection",
      lock_detection: "Screen lock detection",
      suspend_detection: "Suspend detection",
      foreground_fullscreen: "Fullscreen detection",
      dnd: "Do Not Disturb detection",
      notifications: "Desktop notifications",
      autostart: "Launch at startup",
      tray: "System tray",
      transparency: "Window transparency",
      window_positioning: "Window positioning",
    },
  },
};
