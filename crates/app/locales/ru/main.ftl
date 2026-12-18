# zUI UI messages. Keep message IDs and variable names unchanged.

# Window-close dialog
close-dialog-title = Закрыть zUI?
close-dialog-hint = Скрытие оставляет zUI и сервисы работать в трее. Выход останавливает Zapret и Telegram Proxy и завершает приложение.
close-hide = Скрыть в трей
close-exit = Выйти из приложения
close-remember = Запомнить мой выбор
close-remember-setting = Закрывать окно без вопроса, используя сохранённый выбор
close-error-save = Не удалось запомнить выбор. Проверьте журнал и повторите попытку.

# Used in: views/strategies/filters.rs, root/strategy_filters.rs
strategy-list-title = Доступные стратегии
strategy-search-label = Поиск стратегий
strategy-search-placeholder = Поиск по названию или файлу…
strategy-filter-favorites = Только избранное
strategy-filter-reset = Сбросить фильтры
strategy-filter-count = Показано { $shown } из { $total }
strategy-list-empty = Нет доступных стратегий
strategy-list-empty-hint = Установите Zapret или проверьте его файлы на главной
strategy-open-home = Открыть главную
strategy-favorites-empty = Нет избранных стратегий
strategy-favorites-empty-hint = Отметьте стратегии звёздочкой или сбросьте фильтры
strategy-search-empty = Ничего не найдено
strategy-search-empty-hint = Попробуйте другой запрос или сбросьте фильтры

# Used in: views/strategies/card.rs
favorite-add = Добавить в избранное
favorite-remove = Убрать из избранного

# Used in: notifications.rs
ui-zui-error = zUI — ошибка

# Used in: notifications.rs
ui-zui-strategy = zUI — стратегия

# Used in: notifications.rs
ui-zui-update = zUI — обновление

# Used in: root/navigation.rs
ui-home = Главная

# Used in: root/navigation.rs
ui-strategies = Стратегии

# Used in: root/navigation.rs, views/statistics/
ui-statistics = Статистика

# Used in: root/navigation.rs
ui-logs = Логи

# Used in: root/navigation.rs, views/settings/mod.rs
ui-settings = Настройки

# Used in: state/background.rs
ui-winws-exited-and-was-restarted = winws завершился и был перезапущен

# Used in: state/background.rs
ui-could-not-restart-winws-automatic-retries-are = Не удалось перезапустить winws. Автоповторы ограничены тремя попытками

# Used in: state/reports.rs
ui-report-saved-review-it-before-publishing = Отчёт сохранён. Проверьте текст перед публикацией

# Used in: state/settings.rs
ui-settings-saved = Настройки сохранены

# Used in: state/testing.rs
ui-could-not-start-the-selected-strategy-the = Не удалось запустить выбранную стратегию; восстановлена предыдущая

# Used in: state/testing.rs
ui-could-not-restore-zapret-after-testing-see = Не удалось восстановить Zapret после теста. См. журнал

# Used in: state/testing.rs
ui-a-better-strategy-was-found-and-applied = Найдена и применена лучшая стратегия

# Used in: state/testing.rs
ui-a-better-strategy-is-available-on-the = Найдена лучшая стратегия. Выберите её на вкладке «Стратегии»

# Used in: state/testing.rs
ui-test-complete-current-strategy-retained = Тест завершён. Текущая стратегия сохранена

# Used in: state/testing.rs
ui-test-cancelled-previous-state-restored = Тест отменён. Предыдущее состояние восстановлено

# Used in: views/logs.rs
ui-no-events-yet-start-zapret-on-the = Лог пуст. Запустите службу Zapret на вкладке «Главная» для просмотра событий.

# Used in: views/logs.rs
ui-event-log = Журнал событий

# Used in: views/logs.rs
ui-clear-log = Очистить журнал

# Used in: i18n/time.rs
ui-just-now = только что

# Used in: views/statistics/
ui-zui-uptime = Общее время работы

# Used in: views/statistics/
ui-strategy-changes = Смен стратегии

# Used in: views/statistics/
ui-winws-restarts = Автоперезапуски

# Used in: components/cards/install_card.rs
ui-zapret-is-not-installed = Zapret не установлен

# Used in: components/cards/install_card.rs
ui-the-latest-zapret-discord-youtube-release-will = zUI скачает последний выпуск zapret-discord-youtube с GitHub

# Used in: components/cards/install_card.rs
ui-installing = Установка…

# Used in: components/cards/install_card.rs
ui-install-zapret = Установить Zapret

# Used in: components/cards/update_banner.rs
ui-later = Позже

# Used in: components/cards/update_banner.rs
ui-update = Обновить

# Used in: components/cards/update_banner.rs
ui-installing-update = Установка обновления…

# Used in: components/cards/update_banner.rs
ui-restart = Перезапустить

# Used in: components/cards/update_banner.rs
ui-close = Закрыть

# Used in: components/cards/update_banner.rs
ui-updating-zapret = Обновление Zapret…

# Used in: root/handlers/support.rs
ui-report-saved = Отчёт сохранён

# Used in: root/handlers/support.rs
ui-could-not-save-the-report = Не удалось сохранить отчёт

# Used in: root/handlers/support.rs
ui-copied-review-before-submitting = Текст скопирован. Проверьте его перед отправкой

# Used in: root/handlers/telegram.rs
ui-confirm-the-connection-in-telegram-if-no = Подтвердите подключение в Telegram. Если окно не открылось, скопируйте ссылку.

# Used in: root/handlers/telegram.rs
ui-link-copied-open-it-in-telegram-saved = Ссылка скопирована. Откройте её в «Избранном» Telegram.

# Used in: views/dns/mod.rs
ui-running-without-administrator-privileges = Запущено без прав администратора

# Used in: views/dns/mod.rs
ui-dns-and-doh-changes-require-administrator-privileges = Без прав администратора Windows не даст изменить DNS и включить DoH.

# Used in: views/dns/mod.rs
ui-dns-servers = DNS-серверы

# Used in: views/dns/mod.rs
ui-public-dns-helps-with-dns-based-blocking = Помогает, когда сайт блокируют подменой адреса. Прокси-DNS (DNS AI) открывает сервисы с геоблоком, но ведёт их трафик через сторонние серверы: они видят, какие домены вы запрашиваете.

# Used in: views/dns/mod.rs
ui-restore-previous-settings = Вернуть как было

# Used in: views/dns/mod.rs
ui-reset-to-dhcp-automatic = Сбросить DNS на автоматический

# Used in: views/dns/preset_card.rs
ui-applied-doh-registered = Применён · DoH зарегистрирован

# Used in: views/dns/preset_card.rs
ui-applied = Применён

# Used in: views/dns/preset_card.rs
ui-reapply = Переприменить

# Used in: views/dns/preset_card.rs
ui-apply = Применить

# Used in: views/overlays/whats_new.rs, views/settings/support.rs
ui-what-s-new = Что нового

# Used in: views/overlays/whats_new.rs
ui-continue = Продолжить

# Used in: views/settings/appearance.rs
ui-system = Как в системе

# Used in: views/settings/appearance.rs
ui-light = Светлая

# Used in: views/settings/appearance.rs
ui-dark = Тёмная

# Used in: views/settings/appearance.rs
ui-appearance = Внешний вид

# Used in: views/settings/appearance.rs
ui-theme = Тема

# Used in: views/settings/appearance.rs
ui-interface-language = Язык интерфейса

# Used in: views/settings/automation.rs
ui-automation = Автоматизация

# Used in: views/settings/automation.rs
ui-restart-winws-after-a-crash = Включать обход заново, если он остановился

# Used in: views/settings/automation.rs
ui-retest-strategies-when-access-is-lost = Подбирать другую стратегию, когда сервис перестал открываться

# Used in: views/settings/automation.rs
ui-retest-once-a-day = Перепроверять стратегии раз в сутки

# Used in: views/settings/automation.rs
ui-testing-temporarily-stops-zapret-the-app-and = Перепроверка на время останавливает обход. Она идёт, только пока zUI запущен с правами администратора и обход работает

# Used in: views/settings/automation.rs
ui-notifications = Уведомления

# Used in: views/settings/automation.rs
ui-about-errors = Об ошибках

# Used in: views/settings/automation.rs
ui-about-strategies-and-tests = О стратегиях и тестах

# Used in: views/settings/automation.rs
ui-about-updates = Об обновлениях

# Used in: views/settings/automation.rs
ui-notifications-appear-when-the-window-is-minimized = Уведомления приходят при свёрнутом окне

# Used in: views/settings/behavior.rs, views/overlays/onboarding/mod.rs
ui-startup = Запуск

# Used in: views/settings/behavior.rs, views/overlays/onboarding/components.rs
ui-start-zapret-with-zui = Запускать Zapret вместе с zUI

# Used in: views/settings/behavior.rs, views/overlays/onboarding/components.rs
ui-start-telegram-proxy-with-zui = Запускать Telegram-прокси вместе с zUI

# Used in: views/settings/behavior.rs
ui-start-at-windows-sign-in = Автозапуск при входе в Windows

# Used in: views/settings/behavior.rs, views/overlays/onboarding/startup.rs
ui-autostart-does-not-elevate-privileges-zapret-requires = Если zUI запущен от администратора, автозапуск тоже будет с правами и без запроса UAC. Иначе zUI стартует без прав, и обход придётся включать вручную.
autostart-disable-needs-admin = Автозапуск настроен с правами администратора. Чтобы его отключить, перезапустите zUI от администратора.
autostart-task-failed = Планировщик Windows не принял задачу автозапуска (код { $code }).

# Used in: views/settings/behavior.rs
ui-application = Приложение

# Used in: views/settings/behavior.rs
ui-close-to-tray = Сворачивать в трей при закрытии

# Used in: views/settings/behavior.rs
ui-hiding-the-window-keeps-services-running-exit = Скрытое окно сохраняет работу сервисов; «Выйти» останавливает их.

# Used in: views/settings/behavior.rs
ui-open-setup-wizard = Открыть мастер настройки

# Used in: views/settings/behavior.rs
ui-exit-application = Выйти из приложения

# Used in: views/settings/support.rs
ui-about = О приложении

# Used in: views/settings/support.rs
ui-check-for-updates = Проверить обновления

# Used in: views/settings/support.rs
ui-open-data-folder = Открыть папку данных

# Used in: views/settings/support.rs
ui-report-a-problem = Сообщить о проблеме

# Used in: views/settings/support.rs
ui-the-report-includes-the-version-checks-statistics = Отчёт содержит версию, результаты проверок, статистику и последние 250 строк журнала. Секреты прокси не включаются. Проверьте текст перед публикацией.

# Used in: views/settings/support.rs
ui-save-report = Сохранить отчёт

# Used in: views/settings/support.rs
ui-copy-for-github = Копировать для GitHub

# Used in: views/strategies/card.rs
ui-failed-to-start = не запустилась

# Used in: views/strategies/card.rs
ui-select = Выбрать

# Used in: views/strategies/card.rs
strategy-running = Работает

# Used in: views/strategies/card.rs
ui-selected = Выбрана

# Used in: views/strategies/mod.rs
ui-choose-a-strategy-for-your-isp-changing = Способ обхода для вашего провайдера. При смене стратегии работающий обход перезапустится сам

# Used in: views/strategies/mod.rs
ui-tests-strategies-against-discord-and-youtube-zapret = Перебор стратегий с проверкой Discord и YouTube. Интернет на время теста нестабилен, Zapret будет остановлен.

# Used in: views/strategies/mod.rs
ui-dpi-bypass-strategies = Стратегии обхода блокировок DPI

# Used in: views/strategies/testing.rs
ui-testing-requires-administrator-privileges = Для теста нужны права администратора

# Used in: views/strategies/testing.rs
ui-strategy-testing = Подбор стратегии

# Used in: views/strategies/testing.rs
ui-test-strategies = Проверить стратегии

# Used in: views/strategies/testing.rs
ui-cancel = Отмена

# Used in: views/strategies/testing.rs
ui-select-best = Выбрать лучшую

# Used in: views/telegram/connection.rs
ui-downloading = Загрузка…

# Used in: views/telegram/connection.rs, views/overlays/onboarding/components.rs
ui-installed = Установлен

# Used in: views/telegram/connection.rs
ui-install-from-github = Установить с GitHub

# Used in: views/telegram/connection.rs
ui-connection = Подключение

# Used in: views/telegram/connection.rs
ui-stop = Остановить

# Used in: views/telegram/connection.rs
ui-start = Запустить

# Used in: views/telegram/connection.rs
ui-connect-telegram = Подключить Telegram

# Used in: views/telegram/connection.rs
ui-copy-link = Копировать ссылку

# Used in: views/telegram/files.rs
ui-files-and-diagnostics = Файлы и диагностика

# Used in: views/telegram/files.rs
ui-open-log = Открыть журнал

# Used in: views/telegram/files.rs
ui-open-configuration = Открыть конфигурацию

# Used in: views/telegram/files.rs
ui-flowseal-releases = Релизы Flowseal

# Used in: views/telegram/media.rs
ui-if-photos-or-videos-fail-to-load = Если фото и видео не загружаются

# Used in: views/telegram/media.rs
ui-use-dc-4-only = Оставить только DC 4

# Used in: views/telegram/media.rs
ui-clear-dc-ip = Очистить DC → IP

# Used in: views/telegram/mod.rs
ui-flowseal-proxy-runs-separately-from-zapret-connect = Официальный прокси Flowseal. Работает отдельно от Zapret; после запуска подключите его в Telegram Desktop.

# Used in: views/telegram/mod.rs
ui-the-port-status-confirms-that-the-local = Статус порта подтверждает запуск локального прокси. Доступность Telegram проверяется в самом Telegram.

# Used in: views/telegram/mod.rs
ui-stop-the-proxy-try-dc-4-only = Остановите прокси, попробуйте только DC 4 и запустите снова. Если не помогло — очистите DC → IP.

# Used in: views/overlays/onboarding/language.rs
ui-choose-interface-language = Выберите язык интерфейса

# Used in: views/overlays/onboarding/mod.rs
ui-language = Язык

# Used in: views/overlays/onboarding/mod.rs
ui-permissions = Права

# Used in: views/overlays/onboarding/mod.rs
ui-services = Сервисы

# Used in: views/overlays/onboarding/mod.rs
ui-back = Назад

# Used in: views/overlays/onboarding/mod.rs
ui-finish = Готово

# Used in: views/overlays/onboarding/mod.rs
ui-next = Далее

# Used in: views/overlays/onboarding/mod.rs
ui-first-time-setup = Первый запуск

# Used in: views/overlays/onboarding/permissions.rs
ui-administrator-privileges-available = Права администратора есть

# Used in: views/overlays/onboarding/permissions.rs
ui-viewing-and-telegram-proxy-work-without-elevation = Без повышения прав доступны просмотр и Telegram-прокси. Zapret и DNS требуют прав администратора.

# Used in: views/overlays/onboarding/permissions.rs
ui-restart-as-administrator = Перезапустить от администратора

# Used in: views/overlays/onboarding/components.rs
ui-install = Установить

# Used in: views/overlays/onboarding/components.rs
ui-telegram-proxy = Telegram-прокси

# Used in: views/overlays/onboarding/startup.rs
ui-start-zui-when-you-sign-in-to = Запускать zUI при входе в Windows?

# Used in: views/overlays/onboarding/startup.rs
ui-enable = Включить

# Used in: views/overlays/onboarding/startup.rs
ui-disable = Выключить

# Used in: views/overlays/whats_new.rs
whats-new-summary = zUI поддерживает Zapret2 и прежние версии Zapret. Обновление до 2.0.0 снова работает
whats-new-footer = Эти заметки можно снова открыть: Настройки → Помощь
whats-new-featured = главное
whats-new-tagline = после Altair
whats-new-notes = ## Поддержка Zapret2
    - Если zUI снова предлагал установить Zapret 2.0.0, повторите обновление один раз в Orion.
    - zUI сам выбирает ядро для стратегии и сохраняет пользовательские списки при обновлении.
    - При изменении задержки цифры собираются из пикселей, а край карточки подсвечивается в цвет графика.

    ## Обновления на виду
    - Отдельные экраны для обновления zUI и установки или обновления Zapret.
    - Настоящий прогресс скачивания, объём и средняя скорость загрузки.
    - Проверка файлов и установка показаны отдельными этапами без выдуманных процентов.

    ## Понятный результат
    - Ошибка остаётся на экране с подробностями и кнопкой повторной попытки.
    - После обновления zUI достаточно нажать «Перезапустить».
    - Выход во время установки не прерывает замену файлов; окно можно свернуть.

    ## Обход под контролем
    - После обновления Zapret возвращается ранее работавший обход. Если он был выключен, сам не включится.
    - Видно, удалось ли вернуть подключение, и почему запуск не получился.
    - Анимация учитывает системное уменьшение движения и активность окна.
whats-new-update-example = Пример экрана обновления

# Dynamic UI messages

# Dedicated installation and update screens
install-app-context = Обновление приложения
install-zapret-context = Компоненты / Zapret
install-app-title = Обновляем zUI
install-app-hint = Настройки и избранное сохранятся
install-zapret-title = Обновляем Zapret
install-zapret-first-title = Устанавливаем Zapret
install-zapret-hint = Файлы и стратегии для обхода блокировок
install-app-ready = Всё готово к перезапуску
install-app-ready-hint = Новая версия установлена. Перезапустите zUI, чтобы начать работу.
install-zapret-ready = Zapret установлен
install-zapret-ready-hint = Файлы и стратегии готовы к работе
install-failed-title = Не удалось завершить установку
install-failed-hint = Причина указана в подробностях. После её устранения можно повторить попытку.
install-stage-preparing = Получаем сведения об обновлении
install-stage-downloading = Скачиваем обновление
install-stage-verifying = Проверяем файлы
install-stage-installing = Устанавливаем файлы
install-step-download = Скачать
install-step-verify = Проверить
install-step-install = Установить
install-step-count = Шаг { $step } из 3
install-transfer = { $received } из { $total } МБ
install-transfer-unknown = Загружено { $received } МБ
install-speed = { $speed } МБ/с
install-preparing-hint = Подключаемся к GitHub
install-verifying-hint = Проверка целостности файлов
install-installing-hint = Не закрывайте приложение
install-complete = Установка завершена
install-failed-status = Установка прервана
install-version = Версия { $version }
install-see-details = Подробности ошибки — ниже
install-bypass-paused = Обход приостановлен
install-bypass-resume = После обновления включим его с вашей стратегией
install-bypass-running = Обход включён
install-bypass-strategy = Работает выбранная стратегия
install-bypass-off = Обход выключен
install-bypass-check = Устраните причину и включите обход на главной
install-bypass-manual = Вы сможете включить его на главной
install-retry = Попробовать снова
install-return = Вернуться
install-keep-version = Оставить прежнюю версию
install-restart = Перезапустить zUI
install-done = Готово
install-details = Подробности
install-close-busy = Дождитесь завершения установки. Окно можно свернуть.
install-restart-hint = При перезапуске обход ненадолго остановится
install-no-app-restart = Перезапуск zUI не нужен
install-failed-footer = Повторите попытку или вернитесь в приложение

# Used in: tray.rs
tray-window-unavailable = Окно Windows недоступно

# Used in: tray.rs
tray-registration-failed = Не удалось зарегистрировать сообщения трея

# Used in: tray.rs
tray-handler-failed = Не удалось подключить обработчик трея

# Used in: tray.rs
tray-icon-failed = Windows не удалось создать значок в трее

# Used in: tray.rs
tray-windows-only = Трей поддерживается только в Windows

# Used in: controllers/telegram.rs
telegram-installing = Загрузка официального релиза и проверка SHA-256…

# Used in: controllers/telegram.rs
telegram-media-saved = Настройка сохранена. Запустите прокси снова.

# Used in: controllers/telegram.rs
install-interrupted = Ошибка: установка прервана

# Used in: controllers/services.rs
services-interrupted = Проверка сервисов прервана

# Used in: controllers/diagnostics.rs
test-stop-failed = Тест стратегий отменён: не удалось остановить Zapret

# Used in: controllers/diagnostics.rs
test-interrupted = Тест стратегий прерван

# Used in: controllers/update.rs
update-check-interrupted = Проверка обновлений прервана

# Used in: controllers/update.rs
worker-interrupted = поток прерван

# Used in: controllers/zapret/poll.rs
install-worker-interrupted = Ошибка установки: поток прерван

# Used in: controllers/zapret/process.rs
zapret-exited = Процесс завершился. Причина — в журнале событий.

# Used in: controllers/zapret/process.rs
zapret-installing = Идёт установка Zapret

# Used in: controllers/zapret/process.rs
zapret-testing = Идёт тест стратегий

# Used in: controllers/zapret/process.rs
zapret-no-strategies = Ошибка: нет доступных стратегий

# Used in: controllers/zapret/process.rs
zapret-stop-failed = Не удалось остановить процесс. См. журнал.

# Used in: controllers/zapret/mod.rs, controllers/zapret/process.rs, controllers/zapret/strategies.rs
zapret-stopped = Остановлено

# Used in: controllers/zapret/mod.rs
zapret-missing-strategies = Нет стратегий. Проверьте runtime/zapret.

# Used in: controllers/dns.rs
dns-applying = Выполняется настройка DNS…

# Used in: controllers/dns.rs
dns-system-settings = Исходные настройки системы

# Used in: controllers/dns.rs
dns-snapshot-present = Есть сохранённый снимок DNS

# Used in: controllers/dns.rs
dns-interrupted = Ошибка: задача DNS прервана. Снимок сохранён на диске.

# Used in: controllers/update.rs, state/background.rs, components/cards/update_banner.rs
update-version-available = Доступна версия { $version }

# Used in: components/cards/update_banner.rs
update-version-installed-restart = Обновлено до { $version }. Нужен перезапуск.

# Used in: controllers/update.rs
update-version-installed = Обновлено до { $version }

# Used in: controllers/update.rs, components/cards/update_banner.rs
update-error = Ошибка обновления: { $error }

# Used in: components/cards/update_banner.rs, controllers/zapret/poll.rs
zapret-update-available = Доступна новая версия Zapret: { $version }

# Used in: views/telegram/files.rs
data-directory = Каталог: { $directory }

# Used in: views/strategies/testing.rs
test-progress = Проверено { $done } из { $total }…

# Used in: views/logs.rs
logs-count = { $count ->
        [one] Всего: { $count } запись
        [few] Всего: { $count } записи
        [many] Всего: { $count } записей
       *[other] Всего: { $count } записей
    }

# Used in: views/strategies/card.rs
test-score = { $passed }/{ $total }, { $latency } мс

# Used in: root/lifecycle.rs
tray-unavailable = Трей недоступен: { $error }. Для выхода используйте кнопку в настройках.

# Used in: platform/autostart.rs
uac-launch-failed = UAC: запуск отменён или недоступен ({ $code })

# Used in: controllers/telegram.rs
telegram-error = Ошибка TG WS Proxy: { $error }

# Used in: controllers/telegram.rs
operation-error = Ошибка: { $error }

# Used in: controllers/telegram.rs
telegram-link-error = Ошибка ссылки: { $error }

# Used in: controllers/telegram.rs
telegram-installed = Установлен TG WS Proxy { $version }. Нажмите «Запустить».

# Used in: controllers/telegram.rs, controllers/zapret/poll.rs
install-error = Ошибка установки: { $error }

# Used in: controllers/update.rs
update-check-error = Не удалось проверить обновления: { $error }

# Used in: controllers/zapret/mod.rs
strategies-load-error = Ошибка загрузки стратегий: { $error }

# Used in: controllers/zapret/mod.rs
runtime-strategies = Каталог runtime: { $directory } · стратегий: { $count }

# Used in: controllers/zapret/process.rs
zapret-running = Работает (PID: { $pid })

# Used in: controllers/zapret/process.rs
zapret-start-error = Ошибка запуска: { $error }

# Used in: controllers/zapret/strategies.rs
strategy-selected = Выбрана стратегия: { $strategy }

# Used in: controllers/zapret/poll.rs
zapret-update-check-error = Проверка обновления Zapret: { $error }

# Used in: controllers/zapret/poll.rs
zapret-installed = Zapret { $version } установлен

# Used in: controllers/diagnostics.rs
test-complete-count = Тест стратегий завершён: проверено { $count }

# Used in: state/lifecycle.rs
settings-restored-from-backup = Не удалось прочитать настройки ({ $error }). Восстановлена предыдущая копия, подробности в журнале.

# Used in: state/lifecycle.rs
settings-reset-to-defaults = Не удалось прочитать настройки ({ $error }). Используются настройки по умолчанию, подробности в журнале.

# Used in: state/lifecycle.rs
telegram-stop-error = Ошибка остановки TG WS Proxy: { $error }

# Used in: controllers/dns.rs
dns-error = Ошибка DNS: { $error }

# Used in: views/settings/support.rs
version-label = Версия: { $version }

# Used in: state/settings.rs
settings-save-error = Ошибка сохранения: { $error }

# Used in: state/strategies.rs
strategy-changed = Стратегия изменена: { $strategy }

# Used in: state/background.rs
update-ready-version = Обновление готово. Перезапустите приложение: { $version }

# Used in: i18n/time.rs
duration-days-hours = { $days } д { $hours } ч

# Used in: i18n/time.rs
duration-hours-minutes = { $hours } ч { $minutes } мин

# Used in: i18n/time.rs
duration-minutes = { $minutes } мин

# Used in: i18n/time.rs
time-ago = { $duration } назад

# Used in: views/dns/preset_card.rs
dns-preset-public-description = Публичный DNS, не обходит DPI и геоблок

# Used in: views/dns/preset_card.rs
dns-preset-dnsai-description = DNS AI: обход блокировок и геоблока (сторонний сервис)

# Used in: views/telegram/mod.rs
telegram-title = Telegram · TG WS Proxy

# Process observations and native Windows UI

# Used in: views/settings/appearance.rs
locale-credit = Перевод: { $names }

# Used in: controllers/dns.rs
dns-applied = Настройки DNS применены

# Used in: controllers/dns.rs
dns-restored = Исходные настройки DNS восстановлены

# Used in: controllers/dns.rs
dns-reset = DNS сброшен к DHCP

# Used in: root/view_data.rs
telegram-stopped = Остановлен

# Used in: root/view_data.rs
telegram-starting = Запускается…

# Used in: root/view_data.rs
telegram-listening = Слушает { $endpoint } · подключите Telegram

# Used in: root/view_data.rs
telegram-exited = TG WS Proxy завершился ({ $status }). Подробности в журнале прокси.

# Used in: root/view_data.rs
telegram-process-error = Ошибка проверки TG WS Proxy: { $error }

# Used in: root/view_data.rs
telegram-port-unresponsive = Процесс запущен, но порт не отвечает. Откройте журнал прокси.

# Used in: tray.rs
tray-tooltip = zUI — открыть приложение

# Used in: tray.rs
tray-open = Открыть zUI

# Used in: tray.rs
tray-exit = Выход

# Used in: root/lifecycle.rs
window-close-tray-failed = Не удалось свернуть в трей. Для выхода выключите сворачивание или нажмите «Выйти из приложения».

# Statistics: saved results and recent activity.
statistics-intro = Последняя проверка, общее время работы и недавние события
statistics-last-check = Последняя проверка
statistics-open-testing = К тестированию
statistics-check-success = Все цели доступны
statistics-check-partial = Часть целей недоступна
statistics-check-failed = Рабочая стратегия не найдена
statistics-check-cancelled = Проверка прервана
statistics-check-meta = { $time } · Проверено стратегий: { $count }
statistics-best-strategy = Лучший результат проверки
statistics-best-so-far = Лучший результат до остановки
statistics-targets = Доступно целей: { $passed } из { $total }
statistics-latency = Средняя задержка: { $ms } мс
statistics-snapshot-hint = Результат на момент проверки. Текущее состояние соединения может отличаться.
statistics-check-empty = Пока нет результатов
statistics-check-empty-hint = Запустите тестирование стратегий, чтобы сравнить доступность целей и задержку.
statistics-legacy-check = Последний успешный тест: { $time }. Подробные результаты не сохранены.
statistics-uptime-hint = За все запуски приложения
statistics-changes-hint = Выбор другой стратегии
statistics-restarts-hint = Восстановления после остановки winws
statistics-history = Последние события
statistics-history-hint = До 20 последних событий · история сохраняется между запусками
statistics-history-empty = Здесь появится история
statistics-history-empty-hint = Смены стратегии, результаты тестирования и автоматические восстановления.
statistics-event-strategy = Выбрана стратегия: { $strategy }
statistics-event-test = Проверка стратегий завершена
statistics-event-cancelled = Проверка стратегий прервана
statistics-event-recovered = winws автоматически перезапущен
statistics-event-recovery-failed = Не удалось автоматически перезапустить winws
statistics-event-service-down = { $service } не открывался { $duration }

# Startup: real preparation stages shown before the main interface.
startup-settings = Загружаем настройки…
startup-languages = Подключаем переводы…
startup-components = Проверяем компоненты…
startup-updates = Проверяем обновления…
startup-network-hint = При медленной сети проверка обновлений продолжится в фоне
startup-failed = Не удалось подготовить приложение
startup-failed-hint = Повторите запуск подготовки. Если ошибка повторится, перезапустите zUI.
startup-retry = Повторить
settings-ask-elevation = Предлагать запуск от администратора
startup-update-available = Доступна новая версия { $version }
startup-update-none = Обновлений нет
startup-update-background = Проверка обновлений продолжится в фоне
startup-no-admin = Нет прав администратора
startup-no-admin-hint = Без них обход не включится: WinDivert работает только от администратора. Прокси Telegram и настройки доступны и так.
startup-continue = Продолжить

# Used in: views/home.rs, root/sidebar.rs
ui-advanced = Для опытных
home-bypass-on = Обход работает
home-bypass-off = Обход выключен
home-bypass-off-hint = YouTube и Discord могут не открываться
home-bypass-failed = Обход не работает
home-bypass-switch = Обход блокировок
home-service-down = { $service } не открывается
home-service-down-hint = Провайдер мог сменить блокировку
home-checking = Проверяем сервисы
home-checked = Проверено { $ago }
home-latency-day = Задержка за сутки
home-chart-empty = График появится через 15 минут после включения обхода
home-no-data = нет данных
home-axis-day-ago = сутки назад
home-axis-12h = 12 ч назад
home-axis-now = сейчас
home-service-no-outages = без сбоев за сутки
home-service-outages = не открывался { $duration } за сутки
home-service-not-responding = не отвечает
home-service-not-checked = не проверяется
home-latency-ms = { $ms } мс
home-strategy = Способ обхода: { $strategy }
home-strategy-none = не выбран
home-change = Сменить
home-check-now = Проверить сейчас
home-retest = Подобрать заново
pick-running = Подбираем стратегию
pick-progress = Проверено { $done } из { $total }. Обход включится сам
pick-found = Нашли стратегию, с которой всё открывается, и включили обход
pick-partial = Ни одна стратегия не открыла всё. Включили ту, что открыла больше всего
pick-nothing-found = Не нашли стратегию, которая что-то открывает. Проверьте интернет и антивирус
settings-main = Основное
settings-start-with-windows = Запускать вместе с Windows
settings-on-close = При закрытии окна
settings-close-ask = Спрашивать
settings-close-tray = Сворачивать в трей
settings-close-exit = Выходить
settings-more = Дополнительно
settings-help = Помощь
home-latency = Задержка
home-range-hour = Час
home-range-day = Сутки
home-axis-hour-ago = час назад
home-axis-30m = 30 мин назад
home-chart-live-empty = Первая точка появится после проверки сервисов
home-admin-detail = Без них Windows не даст включить обход
home-facts-strategy = стратегия { $strategy }
tg-title = Telegram
tg-intro = Прокси, через который Telegram работает при блокировке. Он не зависит от обхода и включается отдельно
tg-switch = Прокси Telegram
tg-install-title = Прокси для Telegram не установлен
tg-install-hint = zUI скачает TG WS Proxy от Flowseal с GitHub и проверит файл по контрольной сумме
tg-install = Установить прокси
tg-steps = Как подключить
tg-step-start = Включите прокси переключателем вверху
tg-step-connect = Откройте ссылку в Telegram и подтвердите добавление прокси
tg-media-title = Не загружаются фото и видео
tg-media-hint = Выключите прокси, выберите способ и включите снова. Если первый не помог — попробуйте второй
tg-media-dc4 = Только сервер DC 4
tg-media-clear = Без привязки серверов
home-facts-no-strategy = стратегия не выбрана
home-service-opens = открывается
home-service-blocked = не открывается
home-vpn-title = Включён VPN { $name }
home-vpn-title-unnamed = Включён VPN
home-vpn-detail = { $services } { $count ->
        [one] идёт
       *[other] идут
    } через него, а не через обход: проверки и задержка показывают VPN
home-vpn-proxy-title = Включён системный прокси { $server }
home-vpn-proxy-detail = Браузер ходит через него, а не через обход. Проверки zUI идут напрямую
home-vpn-dismiss = Понятно
home-service-via-vpn = через VPN
home-service-via-vpn-down = не отвечает через VPN
home-telegram-off = прокси выключен
home-telegram-client = прокси · клиент подключён
home-telegram-no-client = клиент не подключён к прокси
list-and = и
