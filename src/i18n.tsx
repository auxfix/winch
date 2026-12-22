// #22: English/Russian interface strings. `src/strings.ts` stays the English
// source of truth (and the brand gate reads it); this module bundles the
// Russian mirror and exposes the current locale through React context so
// every mounted tab re-renders when the language setting changes.
import { createContext, useContext, type ReactNode } from "react";
import * as S from "./strings";

export type Locale = "en" | "ru";
export type Language = "system" | "english" | "russian";

export const LANGUAGE_ORDER: Language[] = ["system", "english", "russian"];

export function resolveLocale(language: string | null | undefined): Locale {
  if (language === "russian") return "ru";
  if (language === "english") return "en";
  if (typeof navigator !== "undefined") {
    const lang = (navigator.language || "").toLowerCase();
    if (lang.startsWith("ru")) return "ru";
  }
  return "en";
}

const EN = {
  BRAND_NAME: S.BRAND_NAME,
  TAGLINE: S.TAGLINE,
  FOOTER: S.FOOTER,
  TABS: S.TABS,
  COLOR_THEME: S.COLOR_THEME,
  migrationBanner: S.migrationBanner,
  URL_PLACEHOLDER: S.URL_PLACEHOLDER,
  NOT_A_LINK_HINT: S.NOT_A_LINK_HINT,
  SECTIONS: S.SECTIONS,
  SETTINGS_LABELS: S.SETTINGS_LABELS,
  TEMPLATE_LABELS: S.TEMPLATE_LABELS,
  TEMPLATE_PRESETS: S.TEMPLATE_PRESETS,
  PRESET_OPTIONS: S.PRESET_OPTIONS,
  RESOLUTION_OPTIONS: S.RESOLUTION_OPTIONS,
  CONTAINER_OPTIONS: S.CONTAINER_OPTIONS,
  VIDEO_CODEC_OPTIONS: S.VIDEO_CODEC_OPTIONS,
  AUDIO_CODEC_OPTIONS: S.AUDIO_CODEC_OPTIONS,
  FPS_CAP_OPTIONS: S.FPS_CAP_OPTIONS,
  OUTPUT_LABELS: S.OUTPUT_LABELS,
  PHASE_LABELS: S.PHASE_LABELS,
  FOLDER_PROMPT: S.FOLDER_PROMPT,
  SPACE_PROMPT: S.SPACE_PROMPT,
  AUTH_LABELS: S.AUTH_LABELS,
  COOKIE_REASONS: S.COOKIE_REASONS,
  PLATFORM_NAMES: S.PLATFORM_NAMES,
  NETWORK_LABELS: S.NETWORK_LABELS,
  PROXY_REASONS: S.PROXY_REASONS,
  ERROR_ACTIONS: S.ERROR_ACTIONS,
  COOKIE_BANNER: S.COOKIE_BANNER,
  TECHNICAL_DETAILS: S.TECHNICAL_DETAILS,
  STALE_ENGINE_HINT: S.STALE_ENGINE_HINT,
  SETTINGS_NOTICE: S.SETTINGS_NOTICE,
  QUEUE: S.QUEUE,
  DOWNLOAD: S.DOWNLOAD,
  PREVIEW: S.PREVIEW,
  SHELL: S.SHELL,
  HISTORY_EMPTY: S.HISTORY_EMPTY,
  HISTORY: S.HISTORY,
  HISTORY_CONFIRM: S.HISTORY_CONFIRM,
  HISTORY_DELETE_ERRORS: S.HISTORY_DELETE_ERRORS,
  TIME_REL: S.TIME_REL,
  ENGINE_HINTS: S.ENGINE_HINTS,
  ENGINE_UPDATE_ERRORS: S.ENGINE_UPDATE_ERRORS,
  CLIPBOARD: S.CLIPBOARD,
  UPDATE: S.UPDATE,
  ABOUT: S.ABOUT,
  themeLabel: S.themeLabel,
};

const RU = {
  BRAND_NAME: "Winch",
  TAGLINE: "Забирайте видео себе.",
  FOOTER: "Winch · Работает на yt-dlp",
  TABS: { download: "Загрузка", history: "История", settings: "Настройки" },
  COLOR_THEME: (theme: S.Theme) =>
    `Цветовая тема: ${theme}`,
  migrationBanner: (downloads: number) =>
    `Настройки и загрузки (${downloads}) импортированы из прежней версии`,
  URL_PLACEHOLDER: "Вставьте ссылку — YouTube, Instagram, VK, Rutube или любой другой сайт",
  NOT_A_LINK_HINT: "Это не похоже на ссылку",
  SECTIONS: {
    downloads: "Загрузки",
    output: "Вывод",
    authorization: "Авторизация",
    network: "Сеть",
    interface: "Интерфейс",
    engine: "Движок",
    advanced: "Дополнительно",
  },
  SETTINGS_LABELS: {
    savePath: "Путь сохранения",
    browse: "Обзор…",
    theme: "Тема",
    themeSystem: "Системная",
    themeLight: "Светлая",
    themeDark: "Тёмная",
    engine: "Движок",
    enginePlaceholder: "авто — встроенный или обновлённый",
    engineClear: "Очистить",
    updateEngine: "Обновить движок",
    updatingEngine: "Обновление…",
    reset: "Сбросить настройки",
    resetConfirm: (section: string) => `Сбросить настройки раздела «${section}»?`,
    laterHint: "Остальные настройки появятся в следующих обновлениях.",
    language: "Язык",
    languageSystem: "Системный",
    languageEnglish: "English",
    languageRussian: "Русский",
    clipboardWatcher: "Следить за буфером обмена",
    clipboardWatcherHint:
      "Пока Winch открыт, скопированная ссылка предлагает быстрое превью — сама загрузка не начинается.",
  },
  TEMPLATE_LABELS: {
    template: "Шаблон имени файла",
    quickChoices: "Готовые шаблоны",
    example: (name: string) => `Пример: ${name}`,
    invalidToken: (valid: string) => `Неизвестный токен — допустимые: ${valid}`,
    subfolders: "Раскладывать по папкам платформ",
  },
  TEMPLATE_PRESETS: [
    { id: "title", label: "Название", template: "{title}" },
    { id: "title-quality", label: "Название [качество]", template: "{title} [{quality}]" },
    { id: "channel-title", label: "Канал — Название", template: "{channel} - {title}" },
  ],
  PRESET_OPTIONS: [
    { id: "audio-mp3", label: "Аудио · MP3" },
    { id: "audio-m4a", label: "Аудио · M4A" },
    { id: "audio-original", label: "Аудио · оригинал" },
    { id: "video-mp4", label: "Видео · универсальный MP4" },
    { id: "video-best", label: "Видео · лучшее качество" },
    { id: "custom", label: "Настраиваемый" },
  ],
  RESOLUTION_OPTIONS: [
    { value: 0, label: "Лучшее доступное" },
    { value: 360, label: "360p" },
    { value: 480, label: "480p" },
    { value: 720, label: "720p" },
    { value: 1080, label: "1080p" },
    { value: 2160, label: "2160p (4K)" },
    { value: 4320, label: "4320p (8K)" },
  ],
  CONTAINER_OPTIONS: [
    { value: "mp4", label: "MP4" },
    { value: "webm", label: "WebM" },
    { value: "mkv", label: "MKV" },
  ],
  VIDEO_CODEC_OPTIONS: [
    { value: "", label: "Лучшее доступное" },
    { value: "h264", label: "H.264" },
    { value: "vp9", label: "VP9" },
    { value: "av1", label: "AV1" },
  ],
  AUDIO_CODEC_OPTIONS: [
    { value: "", label: "Лучшее доступное" },
    { value: "aac", label: "AAC" },
    { value: "mp3", label: "MP3" },
    { value: "opus", label: "Opus" },
  ],
  FPS_CAP_OPTIONS: [
    { value: 0, label: "Без ограничения" },
    { value: 24, label: "24 fps" },
    { value: 30, label: "30 fps" },
    { value: 60, label: "60 fps" },
  ],
  OUTPUT_LABELS: {
    preset: "Пресет",
    resolution: "Разрешение",
    audioQuality: "Качество звука",
    audioAuto: "Авто",
    audioKbps: (kbps: number) => `${kbps} кбит/с`,
    embedMetadata: "Встроить метаданные",
    embedChapters: "Встроить главы",
    embedCover: "Встроить обложку",
    customHint: "Применяется для пресета «Настраиваемый».",
    container: "Контейнер",
    videoCodec: "Видеокодек",
    audioCodec: "Аудиокодек",
    fpsCap: "Ограничение частоты кадров",
    sdrOnly: "Только SDR (без HDR)",
  },
  PHASE_LABELS: { download: "Загрузка", merge: "Сведение", convert: "Преобразование" },
  FOLDER_PROMPT: {
    message: "Папка загрузки отсутствует или недоступна для записи.",
    action: "Выбрать папку загрузки",
  },
  SPACE_PROMPT: { continueAnyway: "Всё равно продолжить", cancel: "Отмена" },
  AUTH_LABELS: {
    source: "Источник cookies",
    cookiesFile: "Файл cookies",
    sourceDefault: "Как для других сайтов",
    sourceBrowser: "Cookies из Chrome",
    sourceFile: "Файл cookies.txt",
    sourceNone: "Нет — скачивать без cookies",
    chipNoLogin: "Вход не требуется",
    chipBrowser: (browser: string) => `Браузер: ${browser}`,
    chipFileOk: "cookies.txt — подходит",
    chipFileBad: (reason: string) => `Проверьте файл (${reason})`,
    chipLoginExpected: (platform: string) =>
      `${platform} обычно требует входа — добавьте файл cookies.txt`,
    warnWrongFile: "Похоже, это не тот файл.",
    warnExpired: "Cookies могли устареть — экспортируйте заново.",
    howTo: "Как получить cookies.txt?",
    hint:
      "По умолчанию cookies не используются. Если сайт просит войти, выберите cookies Chrome (закройте Chrome) или файл cookies.txt; если хранилище браузера заблокировано, загрузка один раз повторится без cookies.",
  },
  COOKIE_REASONS: {
    file_missing: "файл не найден",
    file_not_readable: "файл недоступен для чтения",
    file_empty: "файл пуст",
    file_not_netscape: "это не файл cookies.txt (Netscape)",
  },
  PLATFORM_NAMES: {
    youtube: "YouTube",
    instagram: "Instagram",
    vk: "VK",
    rutube: "Rutube",
    other: "Другой сайт",
  },
  NETWORK_LABELS: {
    proxy: "Прокси",
    proxyPlaceholder: "пусто — напрямую · http(s):// или socks5(h)://host:port",
    override: (platform: string) => `Прокси для ${platform}`,
    overridePlaceholder: "использует общий прокси",
    masked: (masked: string) => `Будет использован как ${masked}`,
    testConnection: "Проверить соединение",
    testing: "Проверка…",
    works: (ms: number) => `Прокси работает (${ms} мс)`,
    directWorks: (ms: number) => `Прямое соединение работает (${ms} мс)`,
    checkProxy: "Прокси недоступен. Проверьте настройки прокси.",
    networkProblem: "Проблема с сетью — прокси ответил или сайт отклонил запрос.",
    invalid: (reason: string) => `Адрес прокси отклонён: ${reason}`,
  },
  PROXY_REASONS: {
    proxy_bad_scheme: "схема должна быть http, https, socks5 или socks5h",
    proxy_bad_host: "не указан хост",
    proxy_bad_port: "порт должен быть числом от 1 до 65535",
  },
  ERROR_ACTIONS: {
    choose_folder: "Выбрать другую папку",
    shorten_name: "Укоротить шаблон имени",
    check_proxy: "Проверить настройки прокси",
    add_cookies: "Добавить cookies.txt",
    setup_proxy: "Настроить прокси",
    update_engine: "Обновить движок",
    open_settings: "Открыть настройки",
    retry: "Повторить",
  },
  COOKIE_BANNER: {
    text: "Cookies не сработали для этой загрузки. Закройте Chrome и повторите или выберите cookies.txt (экспортируется один раз и используется повторно).",
    pick: "Выбрать cookies.txt",
  },
  TECHNICAL_DETAILS: "Технические подробности",
  STALE_ENGINE_HINT: "Движок старше 14 дней — обновление может помочь.",
  SETTINGS_NOTICE: "Некоторые значения настроек были некорректны и сброшены по умолчанию.",
  QUEUE: {
    addBtn: "В очередь",
    stateLabels: {
      queued: "В очереди",
      preparing: "Запуск",
      downloading: "Загрузка",
      postprocessing: "Обработка",
      paused: "Пауза",
      completed: "Готово",
      failed: "Ошибка",
      cancelled: "Отменено",
    },
    holdWaiting: (platform: string) => `ждёт другую загрузку с ${platform}`,
    holdRecovered: "останется на паузе, пока вы её не продолжите",
    holdFolder: "Папка загрузки отсутствует или недоступна для записи.",
    resume: "Продолжить",
    pause: "Пауза",
    cancel: "Отмена",
    retry: "Повторить",
    dismiss: "Убрать",
    open: "Открыть",
    restartFromScratch: "Начать заново",
    showInFolder: "Показать в папке",
    copyPath: "Скопировать путь к файлу",
    jobMenu: "Другие действия",
    noHandler: "Нет приложения для открытия этого файла.",
    retryCountdown: (secs: number, attempt: number, total: number) =>
      `Повтор через ${secs} с (${attempt} из ${total})`,
    needsSpace: {
      title: "На диске недостаточно места.",
      continueAnyway: "Всё равно продолжить",
      cancel: "Отмена",
    },
    cancelConfirm: {
      title: "Отменить загрузку?",
      confirm: "Отменить загрузку",
      keep: "Продолжить загрузку",
    },
    restartBanner: (n: number) =>
      `Загрузок на паузе: ${n} — продолжить все`,
    resumeAll: "Продолжить все",
    batchHeader: (title: string, done: number, total: number) =>
      `Плейлист: ${title} (${done} из ${total})`,
    quitDialog: {
      title: (n: number) =>
        `Выйти? Загрузки на паузе: ${n} — их можно продолжить при следующем запуске.`,
      quit: "Выйти",
      stay: "Остаться",
    },
    tip: {
      pause: "Поставить загрузку на паузу",
      resume: "Продолжить загрузку",
      cancel: "Отменить загрузку",
      retry: "Повторить загрузку",
      menu: "Другие действия",
      dismiss: "Убрать из списка",
      open: "Открыть скачанный файл",
    },
    bytesOf: (done: string, total: string | null) =>
      total ? `${done} из ${total}` : done,
    engineLog: "Журнал движка",
    eta: "Осталось",
    starting: "запуск…",
  },
  DOWNLOAD: {
    urlField: "Ссылка",
    pasteBtn: "Вставить",
    pasteTip: "Вставить ссылку из буфера обмена",
    fetchBtn: "Проверить",
    fetching: "Загрузка…",
    modeLabel: "Формат",
    resolutionLabel: "Разрешение",
    mp3: "mp3",
    video: "видео",
    blockedPreflight: "Исправьте недостающие компоненты выше, чтобы включить загрузку.",
    emptyTitle: "Три шага до загрузки",
    steps: ["Вставьте ссылку.", "Выберите формат.", "Добавьте в очередь."],
  },
  PREVIEW: {
    thumbAlt: "Обложка",
    skeleton: "Загрузка превью…",
    kindLabels: {
      video: "Видео",
      audio: "Только звук",
      playlist: "Плейлист",
      live: "Трансляция",
    },
    liveRefusal: "Прямые трансляции пока не поддерживаются",
    bestAvailable: (h: number) => `${h}p — лучшее доступное`,
    loginWarning: (platform: string) =>
      `${platform} обычно требует входа — настройте cookies в настройках, иначе загрузка может не сработать.`,
    playlistLoaded: (loaded: number, total: number) =>
      `Загружено записей: ${loaded} из ${total}`,
    selectAll: "Выбрать все",
    selectNone: "Снять выбор",
    selectedCount: (n: number, m: number) => `Выбрано: ${n} из ${m}`,
    bigPlaylist:
      "В плейлисте больше 200 записей — добавление всех займёт время и заполнит очередь.",
    addSelected: (n: number) => `Добавить ${n} в очередь`,
    retryFetch: "Попробовать снова",
    timeout: "Превью ссылки заняло слишком много времени.",
    duration: "Длительность",
  },
  SHELL: {
    sections: "Разделы",
    dismiss: "Закрыть",
    missingTitle: "Недостающие компоненты",
    missingHint: "Загрузка отключена, пока это не исправлено. Получите набор движка командой",
    missingHintTail:
      ", укажите рабочий файл в разделе «Настройки → Движок» или обновите движок там же.",
    recheck: "Проверить снова",
  },
  HISTORY_EMPTY: { loading: "Загрузка…", empty: "Загрузок пока нет" },
  HISTORY: {
    searchPlaceholder: "Поиск по названию, каналу или ссылке",
    searchLabel: "Поиск в истории",
    platformFilter: "Фильтр по платформе",
    statusFilter: "Фильтр по статусу",
    kindFilter: "Фильтр по типу",
    sortLabel: "Сортировка",
    allPlatforms: "Все платформы",
    allStatuses: "Все статусы",
    allKinds: "Аудио и видео",
    kindAudio: "Аудио",
    kindVideo: "Видео",
    sortNewest: "Сначала новые",
    sortOldest: "Сначала старые",
    sortLargest: "Сначала крупные",
    sortTitle: "Название А–Я",
    chipRemove: (label: string) => `Убрать фильтр «${label}»`,
    nothingMatches: "Ничего не найдено по запросу и фильтрам",
    showMore: "Показать ещё",
    selectAll: "Выбрать все на странице",
    selectRow: (title: string) => `Выбрать ${title}`,
    selected: (n: number) => `Выбрано: ${n}`,
    removeSelected: "Удалить выбранные",
    removeFailed: "Удалить все с ошибкой",
    clear: "Очистить историю",
    open: "Открыть",
    showInFolder: "Показать в папке",
    copyLink: "Скопировать ссылку",
    copyPath: "Скопировать путь к файлу",
    downloadAgain: "Скачать снова",
    redownload: "Скачать заново",
    remove: "Убрать из истории",
    deleteFile: "Удалить файл и убрать запись",
    fileMissing: "Файл отсутствует",
    menu: "Другие действия",
    noHandler: "Нет приложения для открытия этого файла.",
  },
  HISTORY_CONFIRM: {
    removeOne: {
      title: "Убрать запись из истории? Файл останется на диске.",
      confirm: "Убрать",
      cancel: "Оставить",
    },
    removeSelected: (n: number) =>
      `Убрать записей из истории: ${n}? Удаляются только записи — файлы остаются на диске.`,
    removeFailed: {
      title:
        "Убрать все записи с ошибкой из истории? Удаляются только записи — файлы остаются на диске.",
      confirm: "Убрать с ошибкой",
      cancel: "Оставить",
    },
    clear: (n: number) =>
      `Очистить историю? Все записи (${n}) будут убраны из списка — файлы остаются на диске.`,
    clearConfirm: "Очистить историю",
    deleteFile: {
      title: "Удалить файл и убрать запись из истории?",
      trash: "В корзину",
      permanentMore: "Удалить навсегда…",
      cancel: "Оставить",
    },
    deletePermanent: (name: string) =>
      `Удалить «${name}» навсегда? Это действие нельзя отменить.`,
    deletePermanentConfirm: "Удалить навсегда",
  },
  HISTORY_DELETE_ERRORS: {
    entryNotFound: "Этой записи больше нет в истории.",
    noFile: "У этой записи нет файла для удаления.",
    fileMissing: "Файл уже отсутствует — уберём запись вместо удаления.",
    noTrash:
      "В этой системе нет корзины. Ничего не удалено — используйте «Удалить навсегда», чтобы удалить файл окончательно.",
    confirmationRequired: "Для окончательного удаления нужно второе подтверждение.",
    deleteFailed: "Не удалось удалить файл.",
  },
  TIME_REL: {
    justNow: "только что",
    minutes: (n: number) => `${n} мин назад`,
    hours: (n: number) => `${n} ч назад`,
    yesterday: "вчера",
    days: (n: number) => `${n} дн. назад`,
  },
  ENGINE_HINTS: {
    browseSavePath: "Выбрать путь сохранения",
    browseEngine: "Выбрать движок",
    clearEngine: "Очистить движок",
    engineLabel: "Движок:",
    updateFailed: (msg: string) => `Не удалось обновить движок: ${msg}`,
    saveFailed: (msg: string) => `Не удалось сохранить: ${msg}`,
  },
  ENGINE_UPDATE_ERRORS: {
    timeout:
      "Сервер обновлений не ответил вовремя. Проверьте соединение и попробуйте ещё раз.",
    connection:
      "Не удалось связаться с сервером обновлений. Проверьте соединение и попробуйте ещё раз.",
    checksumMismatch:
      "Скачанный движок не совпал с опубликованной контрольной суммой. Прежний движок сохранён.",
    checksumMissing:
      "В опубликованном файле контрольных сумм нет записи для этой сборки движка. Прежний движок сохранён.",
    checksumMalformed:
      "Не удалось прочитать опубликованный файл контрольных сумм. Прежний движок сохранён.",
    checksumUnavailable:
      "Эта сборка движка не публикует файл контрольных сумм, поэтому обновление отклонено.",
    noAsset: "Для этой системы нет обновления движка.",
    httpStatus: "Сервер обновлений отклонил запрос. Попробуйте позже.",
    verificationFailed:
      "Скачанный движок не прошёл проверку. Прежний движок сохранён.",
    io: "Не удалось сохранить обновление движка на диск.",
    other: "Не удалось обновить движок.",
  },
  CLIPBOARD: {
    offer: (link: string) => `Скопирована ссылка: ${link}`,
    preview: "Превью",
    dismiss: "Закрыть",
  },
  UPDATE: {
    check: "Проверить обновления",
    checking: "Проверка…",
    upToDate: (version: string) => `У вас последняя версия (v${version}).`,
    available: (version: string) => `Доступна Winch v${version}.`,
    open: "Открыть страницу загрузки",
    failed: "Не удалось проверить обновления. Проверьте соединение и попробуйте снова.",
    heading: "Обновления",
  },
  ABOUT: {
    open: "О Winch",
    title: "О Winch",
    version: (version: string) => `Версия ${version}`,
    powered: (ytdlp: string) => `Работает на yt-dlp ${ytdlp}, FFmpeg, deno`,
    website: "Сайт",
    issues: "Ошибки и предложения",
    releases: "Релизы",
    licenses: "Сторонние лицензии",
    close: "Закрыть",
    disclaimer:
      "Не связан с YouTube, Instagram, Meta, VK или Rutube и не одобрен ими.",
    attribution: "Работает на yt-dlp",
  },
  themeLabel: (theme: S.Theme) =>
    ({ system: "Системная", light: "Светлая", dark: "Тёмная" })[theme],
} as unknown as typeof EN;

export type Strings = typeof EN;

let currentLocale: Locale = "en";
export function getStrings(locale: Locale = currentLocale): Strings {
  return locale === "ru" ? (RU as unknown as Strings) : EN;
}

const I18nContext = createContext<Strings>(EN);

export function I18nProvider({ locale, children }: { locale: Locale; children: ReactNode }) {
  currentLocale = locale;
  return <I18nContext.Provider value={getStrings(locale)}>{children}</I18nContext.Provider>;
}

export function useStrings(): Strings {
  return useContext(I18nContext);
}
