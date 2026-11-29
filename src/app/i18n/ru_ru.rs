const RU_RU: [&str; TEXT_KEY_COUNT] = [
    // Window: What's New
    "Что нового", // WhatsNewWindowTitle
    "Нажмите, чтобы открыть опрос обратной связи", // WhatsNewFeedbackSurveyTooltip

    // Window: Feedback Survey
    "Необязательно", // FeedbackSurveyOptional
    "Отправка…", // FeedbackSurveySubmitting
    "Отправить отзыв", // FeedbackSurveySubmitFeedback
    "Закрыть", // FeedbackSurveyDismiss
    "Напомнить позже", // FeedbackSurveyRemindLater
    "Пропустить эту версию", // FeedbackSurveySkipVersion
    "Больше не спрашивать", // FeedbackSurveyNeverAskAgain
    "Сведения о конфиденциальности", // FeedbackSurveyPrivacyDetails
    "Отзыв отправляется анонимно.\nНевозможно идентифицировать отправителей или связаться с ними.\nРезультаты голосования могут быть опубликованы, но сообщения остаются приватными.\nНа сервер опроса будет отправлен только следующий набор данных:", // FeedbackSurveyPrivacyCopy
    "• Клиент: SHA-256-хеш случайно созданного UUID из файла hestia.toml\n• URL сервера и базы данных: {server_url}\n• Геолокация сервера: Азиатско-Тихоокеанский регион", // FeedbackSurveyPrivacyPayload
    "Результаты опроса можно посмотреть здесь:", // FeedbackSurveyResultsHeader
    "• Текущий: ", // FeedbackSurveyResultsOngoing
    "• Предыдущий: ", // FeedbackSurveyResultsPrevious

    // Window: Log
    "Журнал", // LogWindowTitle
    "Журнал скопирован", // LogCopied

    // Window: Tasks
    "Задачи", // TasksWindowTitle
    "Активные", // TasksOngoing
    "Активные ({count})", // TasksOngoingCount
    "Нет активных задач", // TasksNoActiveTasks
    "Завершено", // TasksCompleted
    "Завершено ({count})", // TasksCompletedCount
    "Нет завершённых задач", // TasksNoCompletedTasks
    "Загрузки", // TasksDownloads
    "Загрузки ({count})", // TasksDownloadsCount
    "Установки", // TasksInstalls
    "Установки ({count})", // TasksInstallsCount
    "С ошибкой", // TasksFailed
    "С ошибкой ({count})", // TasksFailedCount
    "Нет задач", // TasksNoTasks
    "В очереди", // TasksStatusQueued
    "Устанавливается", // TasksStatusInstalling
    "Загружается", // TasksStatusDownloading
    "Отменяется", // TasksStatusCanceling
    "Завершено", // TasksStatusCompleted
    "Ошибка", // TasksStatusFailed
    "Отменено", // TasksStatusCanceled
    "Отменяется…", // TasksCanceling
    "Отменить", // TasksCancel
    "Повторить", // TasksRetry
    "Возобновить", // TasksResume
    "Запуск загрузки…", // TasksStartingDownload
    "В очереди…", // TasksQueuedProgress
    "Установка файлов модов…", // TasksInstallingModFiles
    "Отмена задачи…", // TasksCancelingTask

    // Window: Tools
    "Утилиты", // ToolsWindowTitle
    "Добавляйте ярлыки внешних утилит для этой игры и запускайте их из Hestia. При необходимости настройте параметры запуска и закрепите часто используемые утилиты в строке заголовка.", // ToolsDescription
    "Игра не выбрана", // ToolsNoGameSelected
    "Запустить", // ToolsLaunch
    "Задать параметры запуска", // ToolsSetLaunchOptions
    "Открыть папку", // ToolsOpenFolder
    "Открепить от строки заголовка", // ToolsUnpinFromTitlebar
    "Закрепить в строке заголовка", // ToolsPinToTitlebar
    "Удалить", // ToolsRemove
    "Добавить утилиту", // ToolsAddTool
    "Утилита", // ToolsFallbackLabel
    "Игра для добавления утилиты не выбрана", // ToolsNoGameSelectedForAdd
    "Утилита уже добавлена", // ToolsAlreadyAdded
    "Утилита добавлена", // ToolsToolAdded
    "Утилита удалена", // ToolsToolRemoved
    "Для одной игры в строке заголовка можно показать не более 4 утилит", // ToolsTitlebarLimit
    "Достигнут лимит утилит строки заголовка", // ToolsTitlebarLimitReached
    "Файл утилиты отсутствует", // ToolsExecutableMissing
    "Утилита не найдена: {path}", // ToolsNotFound
    "Запущена утилита: {tool}", // ToolsLaunched
    "Не удалось запустить утилиту", // ToolsCouldNotLaunch
    "Не удалось открыть расположение", // ToolsCouldNotOpenLocation
    "Параметры запуска утилиты сохранены", // ToolsLaunchOptionsSaved
    "Утилита добавлена", // ToolsActionAdded
    "Утилита удалена", // ToolsActionRemoved
    "Утилита запущена", // ToolsActionLaunched
    "Новое", // ToolsNewBadge
    "{mod} содержит утилиту: {tool}", // ToolsInstalledModIncludesTool
    "{mod} содержит утилит: {count}", // ToolsInstalledModIncludesTools
    "Открыть утилиты", // ToolsOpenToolsAction

    // Window: Tool Launch Options
    "Задать параметры запуска", // ToolLaunchOptionsWindowTitle
    "Параметры запуска (например, -option value -flag)", // ToolLaunchOptionsHint
    "Сохранить", // ToolLaunchOptionsSave
    "Отмена", // ToolLaunchOptionsCancel

    // Window: Dialogs
    "Сканирование путей…", // DialogScanningPaths
    "Сканировать игры", // DialogFindingPaths
    "Hestia сканирует доступные диски в поисках установленных поддерживаемых игр.", // DialogDeepScanningPaths
    "Результаты сканирования", // DialogScanResults
    "Продолжить", // DialogContinue
    "Остановить сканирование", // DialogStopScan
    "Остановка сканирования…", // DialogStoppingScan
    "Сканирование остановлено.", // DialogScanStopped
    "Сканирование завершено.", // DialogScanCompleted
    "Остановлено", // DialogStopped
    "Не найдено", // DialogNotFound
    "Поиск…", // DialogSearching
    "Найдено", // DialogFound
    "Выбрать…", // DialogChoose
    "Найдено несколько", // DialogMultipleFound
    "Импортированный мод", // DialogImportedMod
    "Отсутствует файл .ini", // DialogMissingIniTitle
    "В родительской папке архива не найден распознаваемый .ini-файл; возможно, архив содержит несколько модов.\nВыберите папки для установки:", // DialogMissingIniPrompt
    "Установить", // DialogInstall
    "Установить вместе", // DialogInstallMerged
    "Установить выбранные папки в одну папку мода и считать их одним модом", // DialogInstallMergedTooltip
    "Установить отдельно", // DialogInstallSeparately
    "Установить выбранные папки в отдельные папки модов", // DialogInstallSeparatelyTooltip
    "Установка не удалась", // DialogInstallFailed
    "Установка недоступна", // DialogInstallUnavailable
    "Не удалось установить {name}: {error}", // DialogInstallFailedFor
    "Не удалось проверить установку {name}: {error}", // DialogInstallInspectionFailed
    "Не удалось отправить установку {name}", // DialogInstallDispatchFailed
    "Не удалось начать установку для {name}: {error}", // DialogInstallStartFailed
    "Сначала выберите игру.", // DialogSelectGameFirst
    "Папки не выбраны", // DialogNoFoldersSelected
    "Установка отменена", // DialogInstallCanceled
    "Установка отменена: {name}", // DialogInstallCanceledMessage
    "Конфликт установки", // DialogInstallationConflict
    "эта папка", // DialogThisFolder
    "Уже существует в:", // DialogAlreadyExistsIn
    "Заменить", // DialogReplace
    "Объединить", // DialogMerge
    "Оставить оба", // DialogKeepBoth
    "Конфликт (замена)", // DialogConflictReplace
    "Конфликт (объединение)", // DialogConflictMerge
    "Конфликт (оставить оба)", // DialogConflictKeepBoth
    "Конфликт (отмена)", // DialogConflictCancel
    "Перетащите моды, чтобы установить их\n\nили\n\nперетащите изображения, чтобы добавить их в:\n{name}", // DialogDropModsImages
    "Перетащите для установки", // DialogDropToInstall
    "Не поддерживается", // DialogUnsupported
    "Не поддерживается: {file}", // DialogUnsupportedFile
    "файл", // DialogFile
    "Архивы", // DialogFileFilterArchives
    "Исполняемый файл", // DialogFileFilterExecutable
    "Все файлы", // DialogFileFilterAllFiles
    "Сначала откройте сведения о непривязанном моде", // DialogOpenUnlinkedModDetailFirst
    "Установка: {count} модов", // DialogInstallingCount
    "Не удалось создать папку модов", // DialogCouldNotCreateModsFolder
    "Установлено", // DialogInstalledAction
    "Установлено: {count} модов", // DialogInstalledCount
    "Установлено: {name}", // DialogInstalledName
    "Синхронизировано", // DialogSyncedAction
    "Обновление недоступно", // DialogUpdateUnavailable
    "Обновление: {title}", // DialogUpdatingTask

    // Main GUI: App Messages
    "Не удалось сохранить настройки", // AppCouldNotSaveSettings
    "Не удалось сохранить данные", // AppCouldNotSaveData
    "Предупреждение: {detail}", // AppLogWarn
    "Ошибка: {detail}", // AppLogError
    "Запуск не удался", // AppLaunchFailed
    "Путь запуска не задан", // AppLaunchPathNotSet
    "Игра не выбрана", // AppGameNotSelected
    "Играть (с модами)", // AppPlayModded
    "Играть (без модов)", // AppPlayVanilla
    "С модами", // AppModded
    "Без модов", // AppVanilla
    "Путь {label} не задан для {game}", // AppLaunchPathNotSetForGame
    "Запущено {game}", // AppLaunchedGame
    "Запущено {game} ({mode})", // AppLaunchedGameMode
    "Для этой версии не настроен опрос обратной связи.", // AppNoFeedbackSurveyConfigured
    "Добавление изображения из буфера обмена…", // AppAddingClipboardImage
    "Не удалось вставить изображение", // AppCouldNotPasteImage
    "Не удалось прикрепить изображения", // AppCouldNotAttachImages
    "Не удалось сохранить изображения", // AppCouldNotSaveImages
    "Изображения добавлены", // AppImagesAddedAction
    "Добавлено изображений: {count}", // AppImagesAdded
    "Не удалось добавить изображения", // AppCouldNotAddImages
    "Смотреть превью", // AppWatchPreview
    "Не удалось открыть браузер", // AppCouldNotOpenBrowser
    "Не удалось обновить моды", // AppCouldNotRefreshMods
    "Просканировано модов: {count}, изменений нет", // AppModsScannedNoChanges
    "Перезагружено: {count} модов, изменений нет", // AppReloadedNoChanges
    "Просканировано модов: {count}", // AppModsScanned
    "Перезагружено: {count} модов", // AppReloaded
    "Добавлено: {count}", // AppReloadAdded
    "Удалено: {count}", // AppReloadRemoved
    "Изменено: {count}", // AppReloadChanged
    "Перезагрузка: {line}", // AppReloadAction
    "Категория", // AppCategoryAction
    "Создано: \"{category}\"", // AppCategoryCreated
    "{mod} не имеет допустимой категории GameBanana; создание категории пропущено", // AppCategorySkippedNoValidGameBananaCategory
    "Опрос", // AppSurveyAction
    "Удалён нечитаемый ожидающий пакет данных отзыва: {error}", // AppSurveyDiscardedUnreadablePendingFeedbackPayload
    "Повторная отправка ожидающего пакета данных отзыва", // AppSurveyRetryingPendingFeedbackPayload
    "Отзыв для {version} отправлен", // AppSurveySubmittedFeedback
    "Ошибка отправки отзыва для {version}: {error}", // AppSurveyFeedbackSubmitFailed
    "Удалён ожидающий пакет данных отзыва для {version}", // AppSurveyDiscardedPendingFeedbackPayload
    "Не удалось отправить отзыв", // AppCouldNotSubmitFeedback
    "Отзыв отправлен", // AppFeedbackSubmitted
    "Загрузка отменена: {title}", // AppDownloadCanceled

    // Main GUI: Chrome
    "\nМенеджер модов", // ChromeAppSubtitle
    "Играть", // ChromePlay
    "Из\nZip/Rar", // ChromeInstallArchive
    "Из\nпапки", // ChromeInstallFolder
    "Папка\nмодов", // ChromeOpenModsFolder
    "Обновить", // ChromeReload
    "Игра не установлена или не настроена.", // ChromeGameNotInstalled
    "Запустить игру с модами через XXMI", // ChromeLaunchWithModsTooltip
    "Запустить игру без модов", // ChromeLaunchWithoutModsTooltip
    "Играть с модами", // ChromePlayWithMods
    "Играть без модов", // ChromePlayWithoutMods
    "Установить мод из архива zip/rar/7z", // ChromeInstallArchiveTooltip
    "Установить мод из уже распакованной папки", // ChromeInstallFolderTooltip
    "Открыть папку модов выбранной игры", // ChromeOpenModsFolderTooltip
    "Поставить", // ChromeInstall
    "Поставить и включить", // ChromeInstallEnabled
    "Поставить выкл.", // ChromeInstallDisabled
    "Повторно просканировать установленные моды и проверить обновления на GameBanana (Ctrl+R)", // ChromeReloadLibraryTooltip
    "Обновить текущий список (Ctrl+R)", // ChromeReloadBrowseTooltip
    "Закрыть", // ChromeClose
    "Восстановить", // ChromeRestore
    "Развернуть", // ChromeMaximize
    "Свернуть", // ChromeMinimize
    "Моды", // ChromeMyMods
    "Каталог", // ChromeBrowse
    "Утилиты (Ctrl+T)", // ChromeToolsTooltip
    "Задачи (Ctrl+J)", // ChromeTasksTooltip
    "Журнал (Ctrl+L)", // ChromeLogTooltip
    "Настройки (Ctrl+P)", // ChromeSettingsTooltip
    "Нет включенных игр", // ChromeNoGamesDetected
    "См. «Настройки → Игры»", // ChromeSeeSettingsGames

    // Main GUI: Browse
    "Найти моды на GameBanana…", // BrowseSearchHint
    "Моды GameBanana", // BrowseModsTitle
    "Персонажи", // BrowseCharacters
    "Популярное", // BrowsePopular
    "Недавно обновлено", // BrowseRecentUpdated
    "Лучшее совпадение", // BrowseBestMatch
    "Модов: {count}", // BrowseModsCount
    "Загрузка…", // BrowseLoading
    "Скрыто из-за NSFW: {count}", // BrowseHiddenNsfwCount
    "Модов: {count}", // BrowseSelectedCharacterModsCount
    "Показать все моды", // BrowseShowAllMods
    "Получение модов с GameBanana…", // BrowseFetchingMods
    "Есть", // BrowseInstalled
    "На страницу", // BrowseOpenInBrowser
    "Не удалось открыть браузер", // BrowseCouldNotOpenBrowser
    "Загрузка дополнительных данных…", // BrowseLoadingMore
    "Для этой игры не настроен список персонажей.", // BrowseNoCharacterList
    "Обновить персонажей", // BrowseRefreshCharacters
    "Очистить этот фильтр", // BrowseClearFilter
    "Выбрано: {name}", // BrowseSelectedCharacter
    "Персонажей: {count}", // BrowseCharacterCount
    "Ожидание", // BrowseWaiting
    "GameBanana не вернул список персонажей.", // BrowseNoCharactersReturned
    "Сведения о моде", // BrowseModDetail
    "Скопировать ID GameBanana", // BrowseCopyGameBananaId
    "ID GameBanana скопирован", // BrowseGameBananaIdCopied
    "Неизвестно", // BrowseUnknown
    "Обновления", // BrowseUpdates
    "Этот мод закрытый.", // BrowsePrivateMod
    "Автоматическая установка отключена. Если у вас есть доступ, можно просмотреть или скачать мод напрямую на GameBanana.", // BrowseAutomaticInstallDisabledAuthorized
    "Этот мод временно скрыт", // BrowseWithheldMod
    "Скрыт пользователем", // BrowseWithheldBy
    "Автоматическая установка отключена, пока скрытие не будет снято.", // BrowseAutomaticInstallDisabledWithheld
    "Нарушение правил", // BrowseRuleViolation
    "Этого мода больше не существует.", // BrowseDeletedModNoLongerExists
    "Этот мод был удалён пользователем", // BrowseDeletedBy
    "Этот мод удалён", // BrowseDeleted
    "Файлы", // BrowseFiles
    "Архивные файлы", // BrowseArchivedFiles
    "Загрузка сведений о моде…", // BrowseLoadingDetails
    "{size} • {date} • {downloads} загрузок", // BrowseFileMetadata
    "Выбрать файлы", // BrowseChooseFiles
    "У этого мода доступно несколько файлов.\nВыберите файлы для загрузки и установки:", // BrowseMultipleFilesPrompt
    "Для этой игры не настроен список категорий персонажей GameBanana.", // BrowseNoConfiguredCharacterCategoryList
    "Персонажи недоступны", // BrowseCharactersUnavailable
    "Ошибка подключения", // BrowseConnectionFailed
    "Время ожидания подключения истекло", // BrowseConnectionTimedOut
    "Ошибка загрузки каталога", // BrowseFailed
    "Ошибка загрузки персонажей", // BrowseCharactersFailed
    "Ошибка загрузки сведений", // BrowseDetailFailed
    "Не удалось загрузить обновления", // BrowseCouldNotLoadUpdates
    "Загружено: {title}", // BrowseDownloaded
    "Не удалось подготовить установку", // BrowseCouldNotPrepareInstall
    "Ошибка загрузки", // BrowseDownloadFailed
    "Подготовка загрузки: {title}", // BrowseResolvingDownload
    "Файлы для загрузки не найдены", // BrowseNoDownloadableFilesFound
    "Файлы не выбраны", // BrowseNoFilesSelected
    "Загрузка добавлена в очередь", // BrowseDownloadQueued
    "Не удалось обновить страницу каталога; используются кэшированные результаты: {warning}", // BrowsePageWarning
    "Ошибка страницы каталога: {error}", // BrowsePageFailed
    "Ошибка обновления категорий персонажей; используются кэшированные результаты: {warning}", // BrowseCharacterCategoriesWarning
    "Ошибка категорий персонажей: {error}", // BrowseCharacterCategoriesFailed
    "Не удалось обновить сведения о моде {mod_id}; используются кэшированные сведения: {warning}", // BrowseDetailWarning
    "Не удалось загрузить сведения о моде {mod_id}: {error}", // BrowseDetailFailedMessage
    "Не удалось обновить данные об обновлениях для мода {mod_id}; используются кэшированные данные: {warning}", // BrowseUpdatesWarning
    "Не удалось загрузить данные об обновлениях для мода {mod_id}: {error}", // BrowseUpdatesFailedMessage
    "Не удалось загрузить {title}: {error}", // BrowseDownloadFailedMessage

    // Main GUI: My Mods
    "Сканирование установленных модов", // LibraryScanningInstalledMods
    "Требуется XXMI Launcher", // LibraryEnsureXxmiInstalled
    "XXMI Launcher нужен, прежде чем Hestia сможет устанавливать или загружать моды для этой игры.", // LibraryInstallXxmiDescription
    "Просканируйте установленные игры или включите игру вручную в настройках.", // LibrarySetupDescription
    "Скачать XXMI", // LibraryDownloadXxmi
    "Сканировать игры", // LibraryFindGamesAndFixPaths
    "Автоматически найти поддерживаемые игры.", // LibraryPathScanDescription
    "Настройки игр", // LibraryGamesSettings
    "Включите игры и задайте пути вручную.", // LibraryGamesSettingsDescription
    "Signature bypasser не установлен", // LibraryNteBypasserMissingTitle
    "Моды NTE не будут загружаться, пока не установлен AyakaNTEModLoader.asi или UniversalSigBypasser.asi.", // LibraryNteBypasserMissingDescription
    "AyakaNTEBypasser", // LibraryNteBypasserAyaka
    "UniversalSigBypasser", // LibraryNteBypasserUniversal
    "Hestia не может вносить изменения в папку этой игры", // LibraryProtectedPathTitle
    "Игра установлена в защищённом расположении ({path}), поэтому Windows не даёт Hestia устанавливать, отключать и переключать моды здесь. Нажмите «Выдать доступ», чтобы ваша учётная запись Windows могла изменять папку игры, для этого потребуется одноразовое подтверждение администратора. Перезапуск от имени администратора тоже работает, но его придётся повторять при каждом запуске, а перетаскивание из Проводника в этом режиме работать не будет.", // LibraryProtectedPathDescription
    "Выдать доступ", // LibraryGrantAccess
    "Перезапустить от имени администратора", // LibraryRestartAsAdmin
    "Фильтр по названию мода...", // LibrarySearchHint
    "Установленные моды", // LibraryInstalledMods
    "Выбрано: {count}", // LibrarySelectedCount
    "Выбрать все видимые моды", // LibrarySelectAllVisibleMods
    "Модов: {count}", // LibraryModsCount
    "1 мод", // LibraryOneMod
    "Назад", // LibraryBack
    "Назад к папкам категорий", // LibraryBackToCategoryFolders
    "{active} Активен • {disabled} Отключён • {archived} Архив", // LibraryCategorySummary
    "Название А-Я", // LibrarySortNameAsc
    "Название Я-А", // LibrarySortNameDesc
    "Новые → старые", // LibrarySortDateDesc
    "Старые → новые", // LibrarySortDateAsc
    "Наименьший → Наибольший размер", // LibrarySortSizeAsc
    "Наибольший → Наименьший размер", // LibrarySortSizeDesc
    "Изменить вид библиотеки и отсортировать установленные моды", // LibrarySortMenuTooltip
    "Порядок модов", // LibrarySortModsHeading
    "Сортировка по названию мода, при отсутствии — по имени папки", // LibrarySortNameTooltip
    "Используется самая новая известная дата установки, изменения содержимого или обновления", // LibrarySortNewestTooltip
    "Сначала используется самая старая известная дата установки, изменения содержимого или обновления", // LibrarySortOldestTooltip
    "Сортирует по общему размеру содержимого мода", // LibrarySortSizeTooltip
    "Группировка модов", // LibraryGroupModsHeading
    "Группирует моды по категориям для каждой игры", // LibraryGroupCategoryTooltip
    "Группирует моды по разделам «Активные», «Отключённые» и «В архиве»", // LibraryGroupStatusTooltip
    "Показывает один непрерывный отсортированный список модов", // LibraryGroupNoneTooltip
    "Вид библиотеки", // LibraryCategoryLayoutHeading
    "Доступно при группировке по категориям.", // LibraryAvailableWhenGroupedByCategory
    "Сначала показывает плитки категорий, затем открывает по одной категории за раз", // LibraryCategoryFoldersTooltip
    "Показывает каждую категорию отдельным разделом в списке модов", // LibraryCategoryListTooltip
    "Порядок категорий", // LibrarySortCategoriesHeading
    "Вручную", // LibraryCategorySortManual
    "Название А-Я", // LibraryCategorySortByNameAsc
    "Меньше всего модов", // LibraryCategorySortByLeastMods
    "Больше всего модов", // LibraryCategorySortByMostMods
    "Используется ваш ручной порядок категорий", // LibraryCategorySortManualTooltip
    "Сортирует категории по названию, а внутри статусных групп сначала учитывает порядок категорий", // LibraryCategorySortByNameTooltip
    "Сначала показываются категории с наибольшим количеством модов", // LibraryCategorySortByMostModsTooltip
    "Сначала показываются категории с наименьшим количеством модов", // LibraryCategorySortByLeastModsTooltip
    "Разное", // LibraryMiscellaneousHeading
    "Внутри статусных групп сначала учитывается порядок категорий, затем выбранная сортировка", // LibrarySortCategoryFirstTooltip
    "Сначала размещает активные моды, затем отключённые и архивные, после чего применяется выбранная сортировка", // LibrarySortStatusFirstTooltip
    "Ставит «Без категории» на первое место в списке категорий и в менеджере категорий", // LibraryUncategorizedFirstListOnlyTooltip
    "Показать/скрыть", // LibraryToggleVisibility
    "Состояние мода", // LibraryModStateHeading
    "Показать все состояния модов", // LibraryShowAllModStates
    "Скрыть все состояния модов", // LibraryHideAllModStates
    "Активные моды", // LibraryEnabledMods
    "Отключённые моды", // LibraryDisabledMods
    "Архивные моды", // LibraryArchivedMods
    "Состояние обновления", // LibraryUpdateStateHeading
    "Показать все состояния обновлений", // LibraryShowAllUpdateStates
    "Скрыть все состояния обновлений", // LibraryHideAllUpdateStates
    "Не привязан", // LibraryUnlinked
    "Актуально", // LibraryUpToDate
    "Доступно обновление", // LibraryUpdateAvailable
    "Проверка пропущена", // LibraryCheckSkipped
    "Источник отсутствует", // LibraryMissingSource
    "Изменён локально", // LibraryModifiedLocally
    "Обновление игнорируется", // LibraryIgnoringUpdate
    "Показывает моды, которые игнорируют текущее обновление или игнорируют обновления до отключения этой опции", // LibraryIgnoringUpdateTooltip
    "Апдейт", // LibraryUpdate
    "Включить", // LibraryEnable
    "Отключить", // LibraryDisable
    "Архив", // LibraryArchive
    "Ещё", // LibraryMore
    "(нет)", // LibraryNone
    "Категорий пока нет.\n\n1. Откройте сведения мода, нажав на карточку.\n2. Нажмите «Без категории» под названием мода.\n3. Нажмите «+ Новая категория» и задайте имя.", // LibraryNoCategoryHelp
    "Категорий пока нет.", // LibraryNoCategoryYet
    "Новая категория", // LibraryNewCategory
    "Открыть", // LibraryOpen
    "Проводник", // LibraryFileExplorer
    "К этому моду не привязан источник GameBanana.", // LibraryNoGameBananaSource
    "Пропустить обновление один раз", // LibraryIgnoreUpdateOnce
    "Игнорирует текущее обновление, если оно доступно. Если обновления пока нет, запоминает текущую удалённую версию и игнорирует следующее обнаруженное обновление.", // LibraryIgnoreUpdateOnceTooltip
    "Синхронизируйте этот мод с GameBanana перед разовым игнорированием обновления", // LibraryIgnoreUpdateOnceDisabledTooltip
    "Синхронизируйте хотя бы один выбранный мод с GameBanana перед разовым игнорированием обновления", // LibraryIgnoreUpdateOnceBulkDisabledTooltip
    "Игнорировать обновление всегда", // LibraryIgnoreUpdateAlways
    "Бессрочно задаёт для мода статус «Игнорировать обновления всегда», пока опция не будет снята", // LibraryIgnoreUpdateAlwaysTooltip
    "Отметить как неизменённый", // LibraryMarkAsNotModified
    "Считает текущие файлы мода неизменёнными. Исходная база установки сохраняется, а правки файлов после этого момента снова будут отмечены как изменения. Обновления будут установлены поверх этих изменений.", // LibraryMarkAsNotModifiedTooltip
    "Вернуть статус изменения", // LibraryRestoreModificationStatus
    "Возвращает статус «Изменён», снова сравнивая файлы мода с исходной базой установки", // LibraryRestoreModificationStatusTooltip
    "Пометить как NSFW", // LibraryMarkAsNsfw
    "Авто", // LibraryNsfwAuto
    "Да", // LibraryNsfwYes
    "Нет", // LibraryNsfwNo
    "Изменён", // LibraryModified
    "\n(Изменён)", // LibraryModifiedSuffix
    "…и ещё {count}", // LibraryAndMore
    "Изм. игнор разово", // LibraryModifiedIgnoringOnce
    "Изм. игнор всегда", // LibraryModifiedIgnoringAlways
    "Изм. есть обн.", // LibraryModifiedUpdateAvailable
    "Игнор разово", // LibraryIgnoringOnce
    "Игнор всегда", // LibraryIgnoringAlways
    "Отсутствует", // LibraryMissing
    "Пропущено", // LibrarySkipped
    "Пусто", // LibraryEmpty
    "Перемещение", // LibraryMoving
    "Переместить сюда", // LibraryMoveHere
    "Открыть {item}", // LibraryOpenItem
    "Перетащить в категорию", // LibraryDropOnCategory
    "Изменить порядок папки", // LibraryReorderFolder
    "Категории", // LibraryCategoriesHeading
    "Папок: {folders} / модов без категории: {uncategorized}", // LibraryFoldersUncategorizedSummary
    "Перетаскивание переключает порядок на ручной", // LibraryDropSwitchesToManualOrder
    "Переименовать", // LibraryRename
    "Переименовать (F2)", // LibraryRenameShortcut
    "Только папка, моды переместить наружу", // LibraryFolderOnlyMoveModsOutside
    "Только моды внутри, оставить папку", // LibraryFolderModsInsideKeepFolder
    "Удаляет только показанные моды. {count} непоказанных модов останутся в этой папке.", // LibraryFolderModsInsideKeepFolderHiddenTooltip
    "Папка вместе с модами внутри", // LibraryFolderAndModsInside
    "{count} модов в этой папке не показано. Очистите поиск/фильтры, чтобы удалить всё внутри.", // LibraryFolderAndModsInsideHiddenTooltip
    "Папка удалена: {category}", // LibraryDeletedFolder
    "Создать категорию", // LibraryContextCreateCategory
    "Выбрать все", // LibraryContextSelectAll
    "Снять выделение", // LibraryContextClearSelection
    "Сортировка", // LibraryContextSortBy
    "Группировка", // LibraryContextGroupBy
    "Открыть папку модов", // LibraryContextOpenModsFolder
    "Из архива .zip/.rar", // LibraryContextInstallArchive
    "Из папки", // LibraryContextInstallFolder
    "Категория создана: {category}", // LibraryCreatedFolder
    "Активен", // LibraryStatusActive
    "Отключён", // LibraryStatusDisabled
    "Архив", // LibraryStatusArchived
    "Сейчас", // RelativeTimeNow
    "Сегодня", // RelativeTimeToday
    "{count}мин", // RelativeTimeMinutes
    "{count}ч", // RelativeTimeHours
    "{count}дн", // RelativeTimeDays
    "Перемещено в корзину", // LibraryRecycledAction
    "Удалено", // LibraryDeletedAction
    "Ошибка удаления", // LibraryDeleteFailed
    "Ошибка отключения", // LibraryDisableFailed
    "Ошибка перемещения в архив", // LibraryArchiveFailed
    "Ошибка включения", // LibraryEnableFailed
    "Ошибка восстановления", // LibraryRestoreFailed
    "Отключено", // LibraryActionDisabled
    "Архивировано", // LibraryActionArchived
    "Включено", // LibraryActionEnabled
    "Возвращено из архива", // LibraryActionUnarchived
    "{action}: {name}", // LibraryActionMessage
    "{action}: {count} модов", // LibraryActionCountMessage
    "{action}: {category} и {count} модов", // LibraryCategoryActionCountMessage
    "В очередь добавлены обновления для {count} модов", // LibraryQueuedUpdates
    "Моды сейчас заблокированы, вероятно, игрой.", // LibraryModsLockedProbablyByGame
    "Пропущены моды, которые сейчас заблокированы, вероятно, игрой.", // LibrarySkippedLockedModsProbablyByGame
    "Ошибка переименования", // LibraryRenameFailed
    "Переименовано", // LibraryActionRenamed
    "Переименовано в: {name}", // LibraryRenamedTo
    "Личная заметка", // LibraryPersonalNote
    "Личная заметка сохранена", // LibrarySavedPersonalNote
    "Личная заметка удалена", // LibraryPersonalNoteRemoved
    "Не удалось сохранить личную заметку", // LibraryCouldNotSavePersonalNote
    "Удалить изображение", // LibraryRemoveImage
    "Нажмите здесь, чтобы", // LibraryClickHereTo
    "добавить изображения вручную.", // LibraryManuallyAddImages
    "Вы также можете перетащить изображения сюда,", // LibraryDropImagesHere
    "или вставить из буфера обмена (CTRL + V).", // LibraryPasteFromClipboard
    "Добавление изображений…", // LibraryAddingImages
    "Добавить изображения", // LibraryAddImages
    "Изображения", // LibraryImagesFileDialog
    "Добавление изображений: {count}", // LibraryAddingImagesCount
    "Не удалось добавить изображения", // LibraryCouldNotAddImages
    "Изображение удалено", // LibraryImageRemoved
    "Не удалось удалить изображение", // LibraryCouldNotRemoveImage
    "Требуется RabbitFX", // LibraryRequiresRabbitFx
    "Описание", // LibraryMetaSourceDescription
    "Описание со страницы GameBanana", // LibraryMetaSourceDescriptionGbTooltip
    "Описание мода", // LibraryMetaSourceDescriptionTooltip
    "Горячие клавиши", // LibraryMetaSourceHotkeys
    "Из .ini-файлов мода", // LibraryMetaSourceHotkeysTooltip
    "В этом моде нет горячих клавиш", // LibraryMetaSourceHotkeysUnavailable
    "Список", // LibraryHotkeysViewList
    "Исходный", // LibraryHotkeysViewRaw
    "Переключить на исходный вид", // LibraryHotkeysSwitchToRaw
    "Переключить на вид списком", // LibraryHotkeysSwitchToList
    "В этом моде нет переключаемых клавиш.", // LibraryHotkeysNoToggleKeys
    "Только чтение", // LibraryHotkeysWriteBlockedLabel
    "Только чтение, пока игра запущена.\nЧтобы менять их на лету, включите «Разрешить Hestia изменять конфигурацию d3dx.ini» в\nОпции > Общие > Операции > Экспериментально, затем перезапустите игру.", // LibraryHotkeysWriteBlockedHint
    "Игра сейчас запущена!", // LibraryHotkeysRunningToast
    "Добавить личную заметку", // LibraryAddPersonalNote
    "Сохранить личную заметку", // LibrarySavePersonalNote
    "Редактируемая заметка пользователя", // LibraryEditableUserNote
    "Изменить личную заметку", // LibraryEditPersonalNote
    "+ Добавить заметку", // LibraryAddNote
    "Локальный", // LibraryLocal
    "Открыть в проводнике", // LibraryOpenInFileExplorer
    "Источник", // LibrarySource
    "• Последняя синхронизация: {age}", // LibraryLastSynced
    "Ресинхр.", // LibraryResync
    "Отвязать", // LibraryUnlink
    "Открыть на GameBanana", // LibraryGameBananaPage
    "Привяжите мод к GameBanana, чтобы включить отслеживание обновлений и синхронизацию метаданных.", // LibraryLinkGameBananaPrompt
    "URL или ID GameBanana", // LibraryUrlOrId
    "Синхронизировать мод", // LibrarySyncMod
    "Параметры обновлений:", // LibraryUpdatePreferences
    "Синхронизация с GameBanana…", // LibrarySyncingGameBanana

    // Window: Profiles
    "Профили", // ProfilesTitle
    "Профиль", // ProfilesLabel
    "По умолчанию", // ProfilesDefault
    "Новый профиль", // ProfilesNew
    "Новый профиль", // ProfilesCreateEmpty
    "Создать отдельный набор модов и категорий", // ProfilesNewDescription
    "Дублировать профиль", // ProfilesDuplicateCurrent
    "Создать копию модов и категорий текущего профиля", // ProfilesDuplicateDescription
    "Открыть папку профилей", // ProfilesOpenFolder
    "Открыть папку с профилями этой игры", // ProfilesOpenFolderTooltip
    "Переименовать профиль", // ProfilesRename
    "Выберите новое имя для этого профиля.", // ProfilesRenameDescription
    "Удалить профиль", // ProfilesDelete
    "Имя профиля", // ProfilesName
    "Введите имя профиля.", // ProfilesNameEmpty
    "Профиль с именем «{name}» уже существует.", // ProfilesNameTaken
    "Переключить профиль", // ProfilesSwitch
    "Переключение профиля…", // ProfilesSwitching
    "Создание профиля…", // ProfilesCreating
    "Дублирование профиля…", // ProfilesDuplicating
    "Удаление профиля…", // ProfilesDeleting
    "Архивация текущего профиля…", // ProfilesArchivingCurrent
    "Распаковка выбранного профиля…", // ProfilesExtractingSelected
    "Копирование выбранного профиля…", // ProfilesCopyingSelected
    "Активация выбранного профиля…", // ProfilesActivatingSelected
    "Неактивные профили сжимаются для экономии места на диске.", // ProfilesInactiveCompressedNote
    "Статус", // ProfilesStatusLabel
    "Активный профиль", // ProfilesStatusActive
    "Ожидает сжатия", // ProfilesStatusQueued
    "Сжимается", // ProfilesStatusRunning
    "Сжат", // ProfilesStatusComplete
    "Ошибка сжатия", // ProfilesStatusFailed
    "Не сжат", // ProfilesStatusUnavailable
    "Размер архива", // ProfilesArchiveSize
    "Размер предыдущего архива", // ProfilesPreviousArchiveSize
    "Архив ещё не создан", // ProfilesNoArchiveYet
    "Размер", // ProfilesUncompressedSize
    "{size} (без сжатия)", // ProfilesUncompressedSizeValue
    "Не удалось выполнить операцию с профилем", // ProfilesOperationFailed
    "Файлы в {folder} открыты в {apps}, закройте их и повторите попытку.", // ProfilesFilesInUse
    "Файлы в {folder} открыты в другой программе, закройте её и повторите попытку.", // ProfilesFilesInUseUnknown
    " и ещё {count}", // ProfilesFilesInUseMore
    "Действия приостановлены:", // ProfilesActionsPausedLabel
    "выполняется другая задача", // ProfilesActionsPausedFallback
    "выполняется операция с профилем", // ProfilesActionsPausedProfileOperation
    "обновляется библиотека", // ProfilesActionsPausedRefreshingLibrary
    "устанавливаются моды", // ProfilesActionsPausedInstallingMods
    "проверяются обновления", // ProfilesActionsPausedCheckingUpdates
    "обновляется Hestia", // ProfilesActionsPausedUpdatingHestia
    "игра запущена", // ProfilesActionsPausedGameRunning
    "моды заблокированы", // ProfilesActionsPausedModsLocked
    "инструмент профилей выполняется", // ProfilesActionsPausedProfileToolRunning
    "Выберите игру для управления профилями.", // ProfilesSelectGame
    "Требуется хотя бы один профиль.", // ProfilesAtLeastOneRequired
    "Переключитесь на другой профиль, прежде чем удалять этот.", // ProfilesSwitchBeforeDelete
    "Удалить профиль «{name}»?", // ProfilesDeleteConfirmation
    "Моды этого профиля будут удалены НАВСЕГДА. Восстановить удалённые данные невозможно.", // ProfilesDeleteConfirmationDetails
    "Профиль создан: {name}", // ProfilesCreated
    "Создана копия профиля: {name}", // ProfilesDuplicated
    "Профиль переименован: {name}", // ProfilesRenamed
    "Профиль удалён: {name}", // ProfilesDeleted
    "Профиль активирован: {name}", // ProfilesActivated
    "Операция с профилем отменена", // ProfilesCanceled
    "Профиль восстановлен", // ProfilesActionRecovered
    "Восстановлено профилей: {count}. Они были найдены в хранилище, но отсутствовали в списке.", // ProfilesRecovered

    // Window: Settings
    "Опции", // SettingsWindowTitle
    "Общие", // SettingsTabGeneral
    "Категории", // SettingsTabCategory
    "Дополнительно", // SettingsTabAdvanced
    "Игры", // SettingsTabGames
    "О программе", // SettingsTabAbout

    // Window: Settings > General > Behavior
    "Поведение", // SettingsGeneralBehaviorSection
    "При запуске игры:", // SettingsGeneralBehaviorWhenLaunchingGame
    "После установки мода:", // SettingsGeneralBehaviorAfterInstallingMod
    "Состояние нового мода:", // SettingsGeneralBehaviorNewModInstallState
    "Авто:\n• Если в категории уже есть включённый мод, новые моды устанавливаются отключёнными.\n• Если включённых модов нет, первый новый мод включается, а остальные устанавливаются отключёнными.\n• Моды без категории всегда устанавливаются отключёнными.", // SettingsGeneralBehaviorNewModInstallStateTooltip
    "При запуске утилиты:", // SettingsGeneralBehaviorWhenLaunchingTool
    "Ничего не делать", // SettingsGeneralBehaviorDoNothing
    "Свернуть Hestia", // SettingsGeneralBehaviorMinimizeHestia
    "Выйти из Hestia", // SettingsGeneralBehaviorExitHestia
    "Добавить в выделенное", // SettingsGeneralBehaviorAddToSelection
    "Открыть сведения о моде", // SettingsGeneralBehaviorOpenModDetail
    "Включён", // SettingsGeneralBehaviorModInstallStateEnabled
    "Отключён", // SettingsGeneralBehaviorModInstallStateDisabled
    "Авто", // SettingsGeneralBehaviorModInstallStateAuto

    // Window: Settings > General > Installed Mods List
    "Список установленных модов", // SettingsGeneralInstalledModsListSection
    "Группировать список:", // SettingsGeneralInstalledModsGroupListBy
    "Вид библиотеки:", // SettingsGeneralInstalledModsCategoryLayout
    "Категория", // SettingsGeneralInstalledModsGroupCategory
    "Статус", // SettingsGeneralInstalledModsGroupStatus
    "Нет", // SettingsGeneralInstalledModsGroupNone
    "Список: группировать по категориям", // SettingsGeneralInstalledModsLayoutList
    "Папки", // SettingsGeneralInstalledModsLayoutFolders
    "Сначала сортировать по категории", // SettingsGeneralInstalledModsSortByCategoryFirst
    "Сортировка по порядку категорий (не обязательно по алфавиту)", // SettingsGeneralInstalledModsSortByCategoryFirstTooltip
    "Сначала сортировать по статусу", // SettingsGeneralInstalledModsSortByStatusFirst
    "Сначала активные моды, затем отключённые и архивные", // SettingsGeneralInstalledModsSortByStatusFirstTooltip
    "Показывать статус мода на карточке", // SettingsGeneralInstalledModsShowModStatusOnCard
    "Показывать категорию на карточке", // SettingsGeneralInstalledModsShowCategoryOnCard
    "Состояние мода всё равно отображается цветной точкой статуса", // SettingsGeneralInstalledModsShowCategoryOnCardTooltip
    "Показывать отключённые моды", // SettingsGeneralInstalledModsShowDisabledMods
    "Показывать архивные моды", // SettingsGeneralInstalledModsShowArchivedMods
    "Показывать моды без категории первыми", // SettingsGeneralInstalledModsShowUncategorizedModsFirst
    "Показывать пустые папки категорий", // SettingsGeneralInstalledModsShowEmptyCategoryFolders

    // Window: Settings > General > Operational
    "Операции", // SettingsGeneralOperationalSection
    "Моды для проверки обновлений:", // SettingsGeneralOperationalModsToCheckForUpdates
    "Автоматически обновлять моды:", // SettingsGeneralOperationalAutomaticallyUpdateMods
    "Активные", // SettingsGeneralOperationalStatusActive
    "Отключённые", // SettingsGeneralOperationalStatusDisabled
    "Архивные", // SettingsGeneralOperationalStatusArchived
    "Также обновлять изменённые моды:", // SettingsGeneralOperationalAlsoUpdateModifiedMods
    "Да", // SettingsGeneralOperationalYes
    "Нет, но показывать кнопку «Обновить»", // SettingsGeneralOperationalNoButShowUpdateButton
    "Нет, скрыть кнопку «Обновить»", // SettingsGeneralOperationalNoAndHideUpdateButton
    "При установке уже существующего мода:", // SettingsGeneralOperationalWhenInstallingExistingMod
    "Всегда спрашивать", // SettingsGeneralOperationalAlwaysAsk
    "Всегда заменять", // SettingsGeneralOperationalAlwaysReplace
    "Всегда объединять", // SettingsGeneralOperationalAlwaysMerge
    "Всегда оставлять оба", // SettingsGeneralOperationalAlwaysKeepBoth
    "При обновлении модов всегда заменять", // SettingsGeneralOperationalAlwaysReplaceOnUpdatingMods
    "При удалении мода:", // SettingsGeneralOperationalWhenDeletingMod
    "Переместить в корзину", // SettingsGeneralOperationalMoveToRecycleBin
    "Удалить навсегда", // SettingsGeneralOperationalDeletePermanently
    "Функции XXMI", // SettingsGeneralXxmiFeaturesSection
    "Сохранять настройки кастомизации модов", // SettingsGeneralOperationalPreserveModSettings
    "Сохраняет внутриигровую настройку модов (персистентные параметры XXMI) при переименовании, отключении, архивировании, обновлении и удалении модов, а также при переключении профилей", // SettingsGeneralOperationalPreserveModSettingsTooltip
    "Разрешить Hestia изменять конфигурацию d3dx.ini", // SettingsGeneralOperationalSendReloadHotkey
    "После изменения активных XXMI-модов при запущенной игре Hestia отправит клавишу перезагрузки XXMI, чтобы игра сразу их подхватила. Также позволяет списку горячих клавиш показывать текущее внутриигровое значение каждого мода и изменять его точными шагами, включая изменения, сделанные собственными клавишами мода", // SettingsGeneralOperationalSendReloadHotkeyTooltip
    "Hestia нужно изменить {code}, чтобы надёжно читать данные кастомизации модов", // SettingsGeneralOperationalD3dxBulletAutosave
    "Hestia нужно изменить {code}, чтобы запускать перезагрузку XXMI и клавиши модов. Клавиши модов, нажатые в Hestia, сработают в игре", // SettingsGeneralOperationalD3dxBulletForeground
    "Изменение этого потребует ручного перезапуска игры", // SettingsGeneralOperationalD3dxBulletRestart
    "Поле", // SettingsGeneralOperationalD3dxStatusField
    "Ожидается", // SettingsGeneralOperationalD3dxStatusExpected
    "Текущее", // SettingsGeneralOperationalD3dxStatusCurrent
    "нет", // SettingsGeneralOperationalD3dxStatusMissing
    "Применить настройки", // SettingsGeneralXxmiFeaturesApplySettings
    "Разрешить Hestia управление", // SettingsGeneralXxmiFeaturesLetHestiaManage
    "Восстановить исходные настройки", // SettingsGeneralXxmiFeaturesRestoreOriginal
    "Исправить настройки", // SettingsGeneralXxmiFeaturesRepairSettings
    "Недоступно", // SettingsGeneralXxmiFeaturesUnavailableAction
    "Не настроено", // SettingsGeneralXxmiFeaturesNotConfigured
    "Настроено частично", // SettingsGeneralXxmiFeaturesPartiallyConfigured
    "Настроено вручную", // SettingsGeneralXxmiFeaturesConfiguredManually
    "Управляется Hestia", // SettingsGeneralXxmiFeaturesManagedByHestia
    "Требуется исправление", // SettingsGeneralXxmiFeaturesNeedsRepair
    "Hestia не может прочитать или изменить d3dx.ini", // SettingsGeneralXxmiFeaturesUnavailable
    "Ограниченные возможности при запущенной игре", // SettingsGeneralOperationalPreserveLimited
    "Полностью работает во время игры", // SettingsGeneralOperationalPreserveFull
    "Автоперезагрузка XXMI при:", // SettingsGeneralOperationalReloadHotkeyTrigger
    "Включение модов", // SettingsGeneralOperationalReloadTriggerEnablingMods
    "Отключение модов", // SettingsGeneralOperationalReloadTriggerDisablingMods
    "Установка модов", // SettingsGeneralOperationalReloadTriggerInstallingMods
    "Удаление модов", // SettingsGeneralOperationalReloadTriggerDeletingMods
    "Обновление модов", // SettingsGeneralOperationalReloadTriggerUpdatingMods
    "Переименование модов", // SettingsGeneralOperationalReloadTriggerRenamingMods
    "Архивация модов", // SettingsGeneralOperationalReloadTriggerArchivingMods
    "Восстановление модов", // SettingsGeneralOperationalReloadTriggerRestoringMods
    "Настройка модов", // SettingsGeneralOperationalReloadTriggerCustomizingMods
    "Переключение профиля", // SettingsGeneralOperationalReloadTriggerProfileSwitch
    "Изменить d3dx.ini для {game}?", // SettingsGeneralOperationalD3dxConflictTitle
    "Чтобы перезагружать моды и читать их кастомизацию во время игры, Hestia добавляет две строки в [System]:\n\t➔ additional_foreground_window = Hestia\n\t➔ settings_auto_save_interval = 1", // SettingsGeneralOperationalD3dxConflictIntro
    "В вашем d3dx.ini уже задано:", // SettingsGeneralOperationalD3dxConflictExisting
    "Заменить? Hestia закомментирует любое конфликтующее значение (останется, но не действует) и разместит свои настройки в помеченном блоке под [System].", // SettingsGeneralOperationalD3dxConflictReplaceDetails
    "Больше ничего в d3dx.ini не меняется. Перед каждым изменением сохраняется резервная копия.", // SettingsGeneralOperationalD3dxConflictNoOtherConfig
    "Игра запущена. После замены\nперезапустите её вручную.", // SettingsGeneralOperationalD3dxConflictRunningRestart

    // Window: Settings > General > Tasks
    "Задачи", // SettingsGeneralTasksSection
    "Вид задач:", // SettingsGeneralTasksLayout
    "Разделы", // SettingsGeneralTasksLayoutSections
    "Вкладки", // SettingsGeneralTasksLayoutTabbed
    "Единый список", // SettingsGeneralTasksLayoutSingleList
    "Очищать завершённые:", // SettingsGeneralTasksClearCompletedTasks
    "Очистить", // SettingsGeneralTasksClearTasks
    "Порядок задач:", // SettingsGeneralTasksOrder
    "Старые → Новые", // SettingsGeneralTasksOldestToNewest
    "Новые → Старые", // SettingsGeneralTasksNewestToOldest

    // Window: Settings > Category
    "Выберите игру для настройки категорий.", // SettingsCategorySelectGame
    "Каталог", // SettingsCategoryBrowseSection
    "Создавать категории GameBanana автоматически", // SettingsCategoryAutoCreateGameBananaCategories
    "Применяется к {game}.", // SettingsCategoryAppliesToGame
    "Категории", // SettingsCategoryCategoriesSection
    "Выбрать все категории", // SettingsCategorySelectAllCategories
    "Снять выбор со всех категорий", // SettingsCategoryUnselectAllCategories
    "Новая", // SettingsCategoryNew
    "Новая категория (Ctrl+N)", // SettingsCategoryNewTooltip
    "Удалить", // SettingsCategoryDelete
    "Без категории", // SettingsCategoryUncategorized

    // Window: Settings > Games
    "Сканировать игры", // SettingsGamesScanTitle
    "Hestia может выполнить глубокий поиск поддерживаемых игр", // SettingsGamesScanDescription
    "Сканировать", // SettingsGamesScanButtonScan
    "Сканирование…", // SettingsGamesScanButtonScanning
    "XXMI", // SettingsGamesXxmiSection
    "Лаунчер XXMI:", // SettingsGamesXxmiLauncher
    "Путь не найден", // SettingsGamesPathNotFound
    "Защищённый путь", // SettingsGamesProtectedPath
    "Использовать путь к модам XXMI по умолчанию для игр", // SettingsGamesUseDefaultXxmiModPath
    "Игры", // SettingsGamesGamesSection
    "EXE-файл игры:", // SettingsGamesGameExeFile
    "Папка модов {code}:", // SettingsGamesGameModsFolder
    "Папка модов (~mods):", // SettingsGamesUnrealModFolder

    // Window: Settings > Advanced > Appearance
    "Внешний вид", // SettingsAdvancedAppearanceSection
    "Язык:", // SettingsAdvancedAppearanceLanguage
    "Стиль шрифта:", // SettingsAdvancedAppearanceFontStyle
    "Классический", // SettingsAdvancedAppearanceFontClassic
    "Современный", // SettingsAdvancedAppearanceFontModern
    "Элегантный", // SettingsAdvancedAppearanceFontElegant
    "Традиционный", // SettingsAdvancedAppearanceFontTraditional
    "Использует системный шрифт интерфейса", // SettingsAdvancedAppearanceFontClassicTooltip
    "Использует шрифт «Selawik»", // SettingsAdvancedAppearanceFontModernTooltip
    "Использует Diphylleia, для жирного текста — Gabriela", // SettingsAdvancedAppearanceFontElegantTooltip
    "Использует New Tegomin, для жирного текста — Coustard", // SettingsAdvancedAppearanceFontTraditionalTooltip
    "Всегда переводить сведения о моде", // SettingsAdvancedAppearanceAlwaysTranslateModDetails
    "При включении описания и метаданные модов автоматически переводятся на выбранный язык при просмотре сведений", // SettingsAdvancedAppearanceAlwaysTranslateModDetailsTooltip
    // Window: Settings > Advanced > Content Restriction
    "Ограничения содержимого", // SettingsAdvancedContentRestrictionSection
    "NSFW-контент:", // SettingsAdvancedContentRestrictionHideUnsafeContents
    "Скрывать NSFW-моды и счётчик", // SettingsAdvancedContentRestrictionHideNsfwHideCounter
    "Скрывать NSFW-моды, показывать счётчик", // SettingsAdvancedContentRestrictionHideNsfwShowCounter
    "Показывать с цензурированными изображениями", // SettingsAdvancedContentRestrictionShowImagesCensored
    "Показывать без ограничений", // SettingsAdvancedContentRestrictionShowUnrestricted

    // Window: Settings > Advanced > Proxy
    "Прокси", // SettingsAdvancedProxySection
    "Адрес прокси:", // SettingsAdvancedProxyAddress
    "Протокол необязателен; адрес без протокола определяется автоматически. Используйте socks5h:// или socks4a:// для DNS через прокси.", // SettingsAdvancedProxyHelp
    "Прокси с аутентификацией не поддерживаются.", // SettingsAdvancedProxyCredentialsUnsupported
    "Введите корректный адрес прокси.", // SettingsAdvancedProxyAddressInvalid
    "Прокси отключен", // SettingsAdvancedProxyDisabled
    "Прокси включен", // SettingsAdvancedProxyEnabled
    "Не удалось подключиться к прокси", // SettingsAdvancedProxyConnectionFailed
    "При запуске Hestia проверяет подключение \nк прокси перед началом операций. \nПри ошибке Hestia продолжит работу без прокси.", // SettingsAdvancedProxyStartupBehavior

    // Window: Settings > Advanced > Cache and Archive
    "Очистка данных", // SettingsAdvancedCacheArchiveSection
    "Размер кэша:", // SettingsAdvancedCacheArchiveCacheSize
    "Текущее использование: {gb} ГБ", // SettingsAdvancedCacheArchiveCurrentUsage
    "Очистить кэш", // SettingsAdvancedCacheArchiveClearCache
    "Кэш очищен", // SettingsAdvancedCacheArchiveCacheCleared
    "Не удалось очистить кэш", // SettingsAdvancedCacheArchiveClearCacheFailed
    "Очистить журнал", // SettingsAdvancedCacheArchiveClearLog
    "Записей журнала: {count}", // SettingsAdvancedCacheArchiveLogEntries
    "Журнал очищен: {count}", // SettingsAdvancedCacheArchiveLogCleared
    "Не удалось очистить журнал", // SettingsAdvancedCacheArchiveClearLogFailed
    "Использование архива: {gb} ГБ", // SettingsAdvancedCacheArchiveArchiveUsage
    "Очистить архив", // SettingsAdvancedCacheArchiveDeleteArchivedMods
    "Перемещено в корзину", // SettingsAdvancedCacheArchiveRecycled
    "Удалено", // SettingsAdvancedCacheArchiveDeleted
    "{count} архивных модов", // SettingsAdvancedCacheArchiveArchivedMods
    "Архивы очищены: {count}", // SettingsAdvancedCacheArchiveArchivesCleared
    "Нет архивов для очистки", // SettingsAdvancedCacheArchiveNoArchivesToClear
    "Не удалось очистить архивы", // SettingsAdvancedCacheArchiveClearArchivesFailed

    // Window: Settings > About
    "от {authors}", // SettingsAboutBy
    "Версия:", // SettingsAboutVersion
    "Нажмите, чтобы показать «Что нового»", // SettingsAboutVersionTooltip
    "Автоматически проверять наличие обновлений", // SettingsAboutAutomaticallyCheckForUpdate
    "Проверка…", // SettingsAboutUpdateChecking
    "Перезапустить для обновления", // SettingsAboutUpdateRestartToUpdate
    "Проверить наличие обновлений", // SettingsAboutUpdateCheckForUpdate
    "Обновлений нет", // SettingsAboutUpdateUpToDate
    "Не удалось проверить", // SettingsAboutUpdateFailedToCheck
    "Требуется ручное обновление", // SettingsAboutUpdateManualRequired
    "Доступно обновление", // SettingsAboutUpdateAvailable
    "Обновление готово", // SettingsAboutUpdateReady
    "Ошибка обновления", // SettingsAboutUpdateFailed
    "Загрузка обновления отменена", // SettingsAboutUpdateDownloadCanceled
    "Дождитесь завершения активных задач перед обновлением", // SettingsAboutUpdateWaitForActiveTasks
    "Не удалось применить обновление", // SettingsAboutUpdateCouldNotApply
    "Hestia установлена в папку, которую этот процесс не может обновить:\n{path}\nПереместите Hestia в другую папку и попробуйте снова или обновите эту установку из процесса с повышенными правами.", // SettingsAboutUpdateManualInstallFolder
    "Источники", // SettingsAboutAttributionSection
    "Источник данных: GameBanana, API используется с разрешения. Метаданные модов, медиафайлы и данные каталога GameBanana получены из GameBanana.", // SettingsAboutAttributionGameBanana

    // Translation strings
    "Перевести (F7)", // TranslationToggleShortcut
    "Перевести заново", // TranslationRetranslate
    "Перевод не удался", // TranslationFailed
    "Перевод выполняется", // TranslationInProgress

    // Settings: Advanced renderer
    "Рендерер Hestia", // SettingsAdvancedRendererSection
    "Отрисовка интерфейса Hestia:", // SettingsAdvancedRendererGraphicsApi
    "Авто (рекомендуется)", // SettingsAdvancedRendererAuto
    "Активный рендерер: {backend}", // SettingsAdvancedRendererActive
    "Изменения вступят в силу после перезапуска Hestia.", // SettingsAdvancedRendererRestartHint
    "Перезапустить", // SettingsAdvancedRendererRestart

    // Fullview image overlay
    "Копировать изображение", // OverlayCopyImage
    "Предыдущее изображение", // OverlayPreviousImage
    "Следующее изображение", // OverlayNextImage
    "Изображение скопировано в буфер обмена", // OverlayImageCopied
    "Не удалось скопировать изображение", // OverlayCouldNotCopyImage
    "Сбросить настройки мода", // LibraryHotkeyClearCustomization
    "Связать мод", // LibraryLinkMod
    "Проверка…", // LibraryChecking
    "Сбросить размер и положение", // ResetWindowLayout
    "Фильтр персонажей", // BrowseFilterCharactersHint
    "Для этого мода не привязан источник GameBanana. Нажмите, чтобы привязать.", // LibraryUnlinkedClickToLink
    "Название Я-А", // LibraryCategorySortByNameDesc
    "Без категории: {status}", // LibraryUncategorizedStatusHeader
    "Макет и порядок", // LibrarySortMenuTitle

    // In-game overlay
    "Внутриигровой оверлей", // SettingsGameOverlay
    "Нажмите {key} во время работы поддерживаемой игры, чтобы просматривать и переключать моды поверх неё.", // SettingsGameOverlayTooltip
    "{key} уже занято другим приложением, поэтому оверлей открывается только кнопкой закрепления.", // GameOverlayHotkeyTaken
    "Не удалось зарегистрировать {key}, поэтому оверлей открывается только кнопкой закрепления.", // GameOverlayHotkeyFailed
    "Не удалось забрать фокус у игры, поэтому нажатия клавиш не дойдут до оверлея.", // GameOverlayFocusTakeFailed
    "Не удалось вернуть фокус игре. Щёлкните по игре, чтобы продолжить.", // GameOverlayFocusReturnFailed
    "Hestia не ответила, поэтому изменение могло не примениться.", // GameOverlayNoAnswer
    "Нажмите {key} в игре, чтобы увидеть изменение.", // GameOverlayPressReloadKey
    "{name} установлен и отключён.", // GameOverlayInstalledNotice
    "Не удалось установить {name}.", // GameOverlayInstallFailedNotice
    "{name} ждёт вашего ответа. Нажмите {key}.", // GameOverlayNeedsAnswerNotice
    "{name} теперь среди ваших модов.", // GameOverlayArrivedNotice
    "для просмотра", // GameOverlayToBrowse
    "Скрыть", // GameOverlayHide
    "Закрыть оверлей", // GameOverlayClose
    "Не сворачивать", // GameOverlayKeepExpanded
    "Открепить · вернуться к {key}", // GameOverlayUnpin
    "Развернуть главное окно Hestia", // GameOverlayOpenHestia
    "Не удалось открыть Hestia: {error}", // GameOverlayCouldNotOpenHestia
    "Показать всех персонажей", // GameOverlayShowAllCharacters
    "Введите для поиска", // GameOverlaySearchHint
    "Непрозрачность", // GameOverlayOpacity
    "Навигация", // GameOverlayHintNavigate
    "Листать моды", // GameOverlayHintMods
    "Листать категории", // GameOverlayHintCategories
    "Включить этот мод, отключить остальные", // GameOverlayHintExclusive
    "Включить этот мод", // GameOverlayHintEnable
    "Установить", // GameOverlayHintInstall
    "Повторить", // GameOverlayHintTryAgain
    "Включить/отключить", // GameOverlayHintToggle
    "Поиск", // GameOverlayHintSearch
    "Закончить ввод", // GameOverlayHintDoneTyping
    "Изменить поиск", // GameOverlayHintEditSearch
    "Очистить поиск", // GameOverlayHintClearSearch
    "Выберите файл для установки", // GameOverlayPickFile
    "Мод с именем «{folder}» уже установлен", // GameOverlaySameName
    "Заменить", // GameOverlayReplace
    "Сначала удалить установленный", // GameOverlayReplaceDetail
    "Объединить", // GameOverlayMerge
    "Добавить новые файлы к установленному", // GameOverlayMergeDetail
    "Оставить оба", // GameOverlayKeepBoth
    "Установить под другим именем", // GameOverlayKeepBothDetail
    "Отмена", // GameOverlayCancel
    "Нет установленных модов", // GameOverlayNoInstalledMods
    "Установите мод, чтобы он появился здесь.", // GameOverlayInstallToSee
    "Нет совпадений", // GameOverlayNoMatches
    "Предыдущая категория", // GameOverlayPreviousCategory
    "Следующая категория", // GameOverlayNextCategory
    "Не удалось связаться с GameBanana. Нажмите Space, чтобы повторить.", // GameOverlayGameBananaFailed
    "На GameBanana нет модов для {name}", // GameOverlayGameBananaNothingFor
    "На GameBanana нет совпадений", // GameOverlayGameBananaNoMatches
    "НОВЫЙ", // GameOverlayNewTag
    "Ожидание", // GameOverlayWaiting
    "Загрузка {percent}%", // GameOverlayDownloadingPercent
    "Загрузка", // GameOverlayDownloading
    "Установка", // GameOverlayInstalling
    "Нужен ваш ответ", // GameOverlayNeedsYourAnswer
    "Установлен, отключён", // GameOverlayInstalledOff
    "Не удалось установить. Нажмите Space, чтобы повторить.", // GameOverlayCouldNotInstallTryAgain
    "Не удалось установить", // GameOverlayCouldNotInstall
    "Нет превью", // GameOverlayNoPreview
    "Горячие клавиши:", // SettingsGameOverlayHotkey
    "Щёлкните, затем нажмите новые клавиши.", // SettingsGameOverlayKeyButtonTooltip
    "Сбросить на {key}", // SettingsGameOverlayResetKey
    "Нажмите клавиши или Esc для отмены", // SettingsGameOverlayPressKeys
    "Используйте Alt или Ctrl с буквой, цифрой или клавишей F.", // SettingsGameOverlayKeyNotAllowed
    "{key} занято Windows, оверлеем или XXMI. Выберите другое сочетание.", // SettingsGameOverlayKeyReserved
    "{key} уже занято другим приложением. Выберите другое сочетание.", // SettingsGameOverlayKeyTaken
    "Ненадолго показывать при запуске игры", // SettingsGameOverlayArrivalStrip
    "Показывает небольшую полоску «{key} для просмотра» на несколько секунд при запуске игры.", // SettingsGameOverlayArrivalStripTooltip
    "Моды с GameBanana", // SettingsGameOverlayGameBanana
    "Бегущая строка клавиш", // SettingsGameOverlayKeyHints
    "Размер интерфейса:", // SettingsInterfaceSize
    "Маленький", // SettingsInterfaceSizeSmall
    "Обычный", // SettingsInterfaceSizeNormal
    "Большой", // SettingsInterfaceSizeLarge
    "Предпросмотр", // SettingsGameOverlayPreview
    "Показывает оверлей поверх Hestia без игры, чтобы его опробовать. Моды, включённые или выключенные в нём, меняются по-настоящему.", // SettingsGameOverlayPreviewTooltip
    "Нужна игра, использующая XXMI.", // SettingsGameOverlayPreviewUnavailable
    "Остановить предпросмотр", // SettingsGameOverlayStopPreview
    "Нажмите {key}, чтобы открыть оверлей.", // SettingsGameOverlayPreviewHint
    "Свой", // SettingsInterfaceSizeCustom
    "Также задаёт размер внутриигрового оверлея. Ctrl + = и Ctrl + - тоже меняют его, Ctrl + 0 возвращает к обычному.", // SettingsInterfaceSizeTooltip
    "Элементы оверлея:", // SettingsGameOverlayComponents
    "Показывает моды с GameBanana после ваших, чтобы устанавливать их, не выходя из игры. Они устанавливаются выключенными.", // SettingsGameOverlayGameBananaTooltip
    "Показывает в верхней части оверлея, что делают клавиши.", // SettingsGameOverlayKeyHintsTooltip
    "Ползунок прозрачности", // SettingsGameOverlayOpacitySlider
    "Показывает в верхней части оверлея ползунок, который делает его прозрачным.", // SettingsGameOverlayOpacitySliderTooltip
    "Кнопка закрепления", // SettingsGameOverlayPinButton
    "Показывает кнопку закрепления, которая оставляет оверлей открытым во время игры.", // SettingsGameOverlayPinButtonTooltip
    "Горячие клавиши мода", // GameOverlayHintHotkeys
    "Показать горячие клавиши", // GameOverlayShowHotkeys
    "Скрыть горячие клавиши", // GameOverlayHideHotkeys
    "{name} установлен.", // GameOverlayInstalledOnNotice
    "Список: группировать по статусу", // SettingsGeneralInstalledModsLayoutStatusList

    // Folder batch selection and actions
    "По текущим фильтрам", // FolderContentsVisible
    "Все моды в выбранных папках", // FolderContentsAll
    "Выбрано папок: {folders} · модов: {mods}", // FolderSelectionSummaryWithMods
    "Выбрано папок: {folders}", // FolderSelectionSummaryFoldersOnly
    "Включить отключённые моды", // FolderBatchActionEnable
    "Отключить включённые моды", // FolderBatchActionDisable
    "Архивировать содержимое", // FolderBatchActionArchive
    "Восстановить и включить", // FolderBatchActionRestore
    "Проверить обновления", // FolderBatchActionCheckUpdates
    "Обновить доступные моды", // FolderBatchActionUpdate
    "Переместить содержимое в категорию…", // FolderBatchActionMoveContents
    "Удалить папки, оставить моды", // FolderBatchActionRemoveFolders
    "Удалить содержимое, оставить папки", // FolderBatchActionDeleteContents
    "Удалить папки и содержимое", // FolderBatchActionDeleteFoldersAndContents
    "Включает все отключённые моды в области; активные соседние моды не отключаются.", // FolderBatchTooltipEnable
    "Отключает все включённые моды в области.", // FolderBatchTooltipDisable
    "Архивирует все моды в области.", // FolderBatchTooltipArchive
    "Возвращает архивные моды в состояние «активен» и включает их.", // FolderBatchTooltipRestore
    "Проверяет выбранные моды по заданным настройкам автообновления.", // FolderBatchTooltipCheckUpdates
    "Обновляет доступные моды в области.", // FolderBatchTooltipUpdate
    "Перемещает выбранное содержимое в категорию.", // FolderBatchTooltipMoveContents
    "Снимает категории со всех модов выбранных папок, назначая «Без категории»; файлы остаются.", // FolderBatchTooltipRemoveFolders
    "Удаляет содержимое согласно заданному способу удаления; папки остаются.", // FolderBatchTooltipDeleteContents
    "Удаляет папки и содержимое согласно заданному способу удаления.", // FolderBatchTooltipDeleteFoldersAndContents
    "Дождитесь завершения текущей операции.", // FolderBatchBusyTooltip
    "Перед удалением папок и их содержимого выберите все моды в выбранных папках.", // FolderDeleteRequiresAllContents
    "Обработка {done}/{total}", // FolderBatchProgress
    "Выполняется…", // FolderBatchWorking
    "{completed} выполнено · {skipped} пропущено · {failed} с ошибкой", // FolderBatchResultSummary
    "{completed} выполнено · {skipped} пропущено · {failed} с ошибкой · Отменено", // FolderBatchResultSummaryCancelled
    "Пакетная операция завершена.", // FolderBatchResultSummaryHidden
    "Пакетная операция отменена.", // FolderBatchResultSummaryHiddenCancelled
    "Выбрать все папки", // FolderSelectAllTooltip
    "Очистить выбор папок", // FolderClearSelectionTooltip
    "Выберите моды для действий с содержимым. Удаление папок всегда снимает категории со всех их модов.", // FolderBatchScopeTooltip
    "Выполнено", // FolderBatchCompleted
    "Пропущено: заблокировано", // FolderBatchSkippedLocked
    "Не поддерживается", // FolderBatchUnsupported
    "Изменено или отсутствует", // FolderBatchChangedMissing
    "Ошибка", // FolderBatchFailed
    "Скрытый мод", // FolderBatchHiddenMod
    "Содержимое: по текущим фильтрам", // FolderBatchScopeSummaryVisible
    "Содержимое: все моды в выбранных папках", // FolderBatchScopeSummaryAll
    "Изменить", // FolderBatchScopeChange
    "Затронуто модов: {mods}", // FolderBatchScopeModCount
    "Подробности", // FolderBatchReportDetails
    "Включите этот мод, чтобы использовать его горячие клавиши.", // GameOverlayHotkeyModOff
    "Клавиша не дошла до игры. Отпустите все клавиши и попробуйте снова.", // GameOverlayHotkeyNotSent
    "Включите «Разрешить Hestia изменять конфигурацию d3dx.ini» в настройках Hestia, чтобы нажимать здесь горячие клавиши модов.", // GameOverlayHotkeyNotAllowed
    "Нажать эту клавишу", // GameOverlayHintPressHotkey

    // Newer mod files
    "Новые файлы", // NewFiles
    "Для этого мода доступны новые файлы.", // NewerFilesTooltip
    "Просмотреть файлы", // ViewFiles
    "Игнорировать", // DismissFileNotice
    "Новый файл", // NewerFile
    "Выбрать файлы", // ChooseUpdateFiles
    "Дополнительные варианты установки", // FileReviewInstallMenu
    "Установить как отдельный мод", // FileReviewInstallSeparate
    "Объединить с установленным модом", // FileReviewInstallMerge
    "Доступны новые файлы, но Hestia не знает, как они связаны с установленной версией. Выберите, как с ними поступить:", // FileReviewIntroNew
    "Доступен новый файл, но Hestia не знает, как он связан с установленной версией. Выберите, как с ним поступить:", // FileReviewIntroNewSingular
    "Выберите файлы, чтобы обновить этот мод, установить их отдельно или объединить с ним.", // FileReviewIntroAll
    "Установлено: {files}", // FileReviewInstalledSummary
    "Заменить этот мод выбранными файлами.", // FileReviewUpdateTooltip
    "Выберите способ установки выбранных файлов.", // FileReviewInstallTooltip
    "Установить отдельно, не меняя этот мод.", // FileReviewSeparateTooltip
    "Добавить в этот мод, заменив файлы с теми же именами.", // FileReviewMergeTooltip
    "Скрыть уведомление для текущих новых файлов. Будущие файлы по-прежнему будут отображаться.", // FileReviewIgnoreTooltip
    "Закрыть без установки.", // FileReviewCloseTooltip
    "Сначала выберите хотя бы один файл.", // FileReviewSelectFilesTooltip
    "Установить выбранные файлы.", // FilePromptInstallTooltip
    "Закрыть без установки.", // FilePromptCancelTooltip
    "Мод изменился. Откройте список файлов снова.", // FileReviewTargetChanged
    "Моды с новыми файлами: {count}", // NewFilesInFolder
    "{title} не обновлён: {file} не завершён. Ничего не изменено.", // ThaliaBundleNotUpdated
    "{title} не обновлён: {file} не завершён. Установлены только нужные ему отдельные файлы.", // ThaliaBundlePartlyUpdated
    "{folder} уже есть среди ваших модов, поэтому оставлена существующая копия.", // ThaliaRequiredCopyKept
    "{title} не обновлён: два его файла записали бы {path}. Ничего не изменено.", // ThaliaBundleClash
    "{title} изменился, пока готовилось обновление, поэтому он не обновлён.", // ThaliaBundleTargetChanged
    "В {title}", // FileInOtherMod
    "Показать описание", // GameOverlayShowInfo
    "Скрыть описание", // GameOverlayHideInfo
    "Описание мода", // GameOverlayHintInfo
    "Следующий источник", // GameOverlayHintNextSource
    "Назад", // GameOverlayHintTurnBack
    "Расположение персонажей:", // SettingsGameOverlayCharacterLayout
    "Карусель (горизонтально)", // SettingsGameOverlayCharacterLayoutCarousel
    "Сетка (вертикально)", // SettingsGameOverlayCharacterLayoutGrid
    "Карусель показывает один ряд, который листается вбок, и колесо мыши сразу выбирает персонажа. Сетка показывает по 7 в ряд, а колесо листает ряды целиком без выбора, так быстрее, когда персонажей много.", // SettingsGameOverlayCharacterLayoutTooltip

    // Framework mods
    "Фреймворк установлен", // FrameworkInstalledAction
    "Фреймворк обновлен", // FrameworkUpdatedAction
    "Копия фреймворка пропущена", // FrameworkCopySkippedAction
    "Фреймворк загружен", // FrameworkFetchedAction
    "Это фреймворк?", // FrameworkQuestionTitle
    "В {name} нет моделей и текстур. Это фреймворк, то есть общая библиотека, которую используют другие моды?", // FrameworkQuestionBody
    "Да, фреймворк", // FrameworkQuestionYes
    "Нет, обычный мод", // FrameworkQuestionNo
    "Более новая копия фреймворка?", // FrameworkCopyQuestionTitle
    "Hestia не может определить, новее ли эта копия {name}, чем ваша.", // FrameworkCopyQuestionBody
    "Ваша: {file}", // FrameworkYourCopy
    "Та копия: {file}", // FrameworkThatCopy
    "Использовать ту копию", // FrameworkUseThatCopy
    "Оставить мою", // FrameworkKeepMine
    "Найдена другая копия этого фреймворка, и Hestia не может определить, новее ли она вашей. Нажмите, чтобы решить.", // FrameworkUndecidedTooltip
    "Ожидание закрытия игры", // TasksWaitingForGameToClose
    "Установить сейчас", // TasksInstallNow

    // 1-click install
    "Мод с GameBanana", // OneClickTaskTitle
    "Это не ссылка GameBanana для установки в 1 клик, поэтому Hestia не может установить по ней.", // OneClickBadLink
    "Hestia уже открыта, но не ответила.", // OneClickNoReply
    "Открыта Hestia из другой папки ({path}), поэтому ссылка ей не передана.", // OneClickOtherProgram
    "Открыта старая версия Hestia. Перезапустите её, чтобы пользоваться установкой в 1 клик.", // OneClickOlderHestia
    "Открытая Hestia не приняла эту ссылку.", // OneClickRefused
    "Hestia предложит установить его при следующем запуске.", // OneClickOfferedNextStart
    "{name} предназначен для игры, которую Hestia не поддерживает.", // OneClickUnsupportedGame
    "{name} уже установлен.", // OneClickAlreadyInstalled
    "Ещё не установлен", // OneClickNotInstalledYet
    "Не удалось подключиться к GameBanana, поэтому установка в 1 клик не началась. Она ждёт в списке задач.", // OneClickUnreachable
    "Мода, на который вы нажали, больше нет на GameBanana.", // OneClickPageGone
    "Файл, на который вы нажали, больше недоступен на GameBanana. Выберите, какой установить.", // OneClickFileUnavailable
    "При установке в 1 клик:", // SettingsOneClickArrival
    "Вывести Hestia на передний план", // SettingsOneClickArrivalFront
    "Оставить Hestia как есть", // SettingsOneClickArrivalStay
    "Когда вы используете установку в 1 клик на GameBanana при открытой Hestia, она либо выходит на передний план, либо остаётся как есть. В любом случае Hestia сразу займётся модом.", // SettingsOneClickArrivalTooltip
    "Свернуть", // GameOverlayMinimize
    "Развернуть", // GameOverlayReturn
];
