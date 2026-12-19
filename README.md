<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="crates/app/assets/mark-white.svg">
    <img src="crates/app/assets/mark.svg" width="72" height="72" alt="Pixel Z">
  </picture>
</p>

<h1 align="center">zUI</h1>

<p align="center">
  <strong>Zapret и Zapret2 для Windows</strong><br>
  zUI подбирает стратегию для вашего провайдера и следит за доступностью YouTube и Discord.
</p>

<p align="center">
  <a href="https://github.com/maybepritz/zUI/releases/latest/download/zUI-x86_64-pc-windows-msvc.zip"><img src="https://img.shields.io/badge/Скачать-для_Windows_x64-23754b?style=for-the-badge" alt="Скачать zUI для Windows x64"></a>
  <a href="https://github.com/maybepritz/zUI/releases/latest"><img src="https://img.shields.io/github/v/release/maybepritz/zUI?style=for-the-badge&amp;label=Версия&amp;color=44464c" alt="Последний выпуск"></a>
</p>

<p align="center">
  <a href="#установка">Установка</a> ·
  <a href="#скриншоты">Галерея</a> ·
  <a href="#возможности">Возможности</a> ·
  <a href="CHANGELOG.md">История версий</a> ·
  <a href="https://github.com/maybepritz/zUI/issues/new">Сообщить о проблеме</a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/home.png">
    <img src="docs/screenshots/home-light.png" width="920" alt="Главная zUI с задержкой YouTube и Discord и графиком за последний час">
  </picture>
</p>

<p align="center">
  <a href="docs/screenshots/home-light.png">Светлая тема</a> ·
  <a href="docs/screenshots/home.png">Тёмная тема</a>
</p>

## Установка

1. [Скачайте ZIP для Windows 10 или 11, x64](https://github.com/maybepritz/zUI/releases/latest/download/zUI-x86_64-pc-windows-msvc.zip) и распакуйте в папку, где можно сохранять файлы.
2. Запустите `zUI.exe`. Для включения обхода и изменения DNS нужны права администратора.
3. В мастере первого запуска установите [сборку Flowseal](https://github.com/Flowseal/zapret-discord-youtube) и нажмите **«Подобрать»**. zUI проверит стратегии на вашем подключении и включит подходящую.

Когда обход работает, zUI раз в минуту проверяет сервисы. На главной можно посмотреть задержку за час или сутки и запустить проверку вручную.

## Скриншоты

Снимки сделаны в сборке Orion с логотипом Pixel Z. Замеры и результаты тестирования приведены для примера. Нажмите на снимок, чтобы открыть его в полном размере.

<table>
  <tr>
    <td width="50%"><strong>Стратегии</strong><br>Поиск, избранное и проверка соединения</td>
    <td width="50%"><strong>Telegram</strong><br>Запуск прокси и подключение по ссылке</td>
  </tr>
  <tr>
    <td><a href="docs/screenshots/strategies.png"><img src="docs/screenshots/strategies.png" alt="Список стратегий и результаты проверок"></a></td>
    <td><a href="docs/screenshots/telegram.png"><img src="docs/screenshots/telegram.png" alt="Подключение Telegram к локальному прокси"></a></td>
  </tr>
  <tr>
    <td><strong>DNS</strong><br>Выбор сервера и возврат прежних настроек</td>
    <td><strong>Настройки</strong><br>Тема, автозапуск и поведение окна</td>
  </tr>
  <tr>
    <td><a href="docs/screenshots/dns.png"><img src="docs/screenshots/dns.png" alt="Настройки DNS"></a></td>
    <td><a href="docs/screenshots/settings.png"><img src="docs/screenshots/settings.png" alt="Основные настройки zUI"></a></td>
  </tr>
</table>

<details>
<summary><b>Что нового в 0.4 Orion</b></summary>

- **Zapret2.** zUI поддерживает Flowseal 2.0.0 и прежние сборки с `winws.exe`. Если обновление предлагалось после каждого запуска, обновите zUI до Orion и повторите обновление Zapret.
- **Установка.** На экране видны скорость загрузки, проверка и замена файлов. После обновления можно проверить, удалось ли восстановить обход.
- **График в 0.4.1.** Успешные замеры сохраняются, даже когда контрольный сайт недоступен.
- **Интерфейс в 0.4.2.** Новый знак Pixel Z меняет цвет вместе с темой. Пока идёт проверка сервисов, по нижнему краю карточек движется полоса пикселей.

<p align="center">
  <a href="docs/screenshots/whats-new.png"><img src="docs/screenshots/whats-new.png" width="760" alt="Экран изменений zUI 0.4.1 Orion"></a>
</p>

[Все изменения по версиям](CHANGELOG.md)

</details>

## Возможности

| Раздел | Что умеет |
| --- | --- |
| **Главная** | Переключатель обхода, задержка YouTube и Discord сейчас, график за час и за сутки, отметки сбоев |
| **Подбор** | Перебор стратегий с избранных, проверка видеоузла YouTube, автоматическое включение лучшей |
| **Стратегии** | Ручной выбор, поиск, избранное, тест всех стратегий с результатом у каждой |
| **DNS** | Публичные DNS и прокси-DNS с шифрованием DoH, возврат прежних настроек, сброс на автоматический |
| **Telegram** | Установка и запуск [TG WS Proxy](https://github.com/Flowseal/tg-ws-proxy), подключение по ссылке |
| **Автоматизация** | Перезапуск winws после сбоя, подбор другой стратегии при потере доступа, перепроверка раз в сутки |
| **Надёжность** | Автозапуск с правами, один экземпляр, остановка процессов при сбое zUI, восстановление повреждённых настроек |
| **Обновления** | zUI и Zapret обновляются с GitHub с проверкой SHA-256 |
| **Интерфейс** | Светлая, тёмная и системная темы, русский и английский, переводы без пересборки |

Автопереключение стратегий и ежедневная перепроверка по умолчанию выключены. Тест стратегий ненадолго останавливает обход, а потом возвращает всё как было.

## Работа с приложением

<details>
<summary><b>Закрытие окна и трей</b></summary>

<br>

В **Настройки → При закрытии окна** выбирается одно из трёх:

- **Спрашивать** – каждый раз показывать вопрос «Скрыть в трей / Выйти».
- **Сворачивать в трей** – zUI и обход продолжают работать, значок остаётся у часов.
- **Выходить** – сервисы останавливаются, приложение закрывается.

Из трея можно снова открыть окно или полностью выйти. Повторный запуск zUI открывает уже работающее окно.

</details>

<details>
<summary><b>Где лежат данные и как перенести zUI</b></summary>

<br>

Папка `runtime` создаётся рядом с `zUI.exe`:

```text
zUI.exe
runtime/
  settings.json       настройки и избранное
  statistics.json     статистика работы
  health.json         история проверок за сутки
  dns_state.json      состояние DNS и данные для возврата
  logs/zui.log        журнал событий
  locales/            пользовательские переводы
  zapret/             установленный Zapret
  tg-ws-proxy/        Telegram-прокси и его настройки
```

Чтобы перенести zUI, выйдите из приложения и скопируйте его вместе с `runtime`. Если меняли DNS через zUI, сначала верните прежние настройки на вкладке DNS.

Папку открывает **Настройки → Помощь → Открыть папку данных**. Другой путь задаётся аргументом `--runtime ПУТЬ` или переменной `ZAPRET_UI_RUNTIME`.

</details>

<details>
<summary><b>Как удалить zUI</b></summary>

<br>

1. Выйдите из zUI через трей.
2. Запустите в папке с zUI:

   ```powershell
   .\zUI.exe --cleanup
   ```

   Команда вернёт DNS, если вы меняли их через zUI, и уберёт автозапуск. Если для этого нужны права администратора, Windows спросит их один раз.
3. Удалите папку с `zUI.exe` и `runtime`.

</details>

## Антивирус и проверка подлинности

**Почему ругается антивирус.** В зависимости от стратегии zUI запускает `winws.exe` или `winws2.exe`. Оба ядра перехватывают сетевые пакеты через драйвер WinDivert. Антивирус может пометить ядро или `WinDivert64.sys` как `HackTool` или `RiskWare`. zUI загружает [сборку Flowseal](https://github.com/Flowseal/zapret-discord-youtube) с GitHub и проверяет SHA-256 архива.

**Если файл ушёл в карантин**, обход не включится, а zUI предложит переустановить Zapret. Восстановите файл в журнале защиты и добавьте в исключения только папку `runtime\zapret` – не весь диск и не папку загрузок.

**«Windows защитила ваш компьютер».** `zUI.exe` пока не подписан сертификатом, поэтому SmartScreen предупреждает о неизвестном издателе. Нажмите **Подробнее → Выполнить в любом случае** – но только для файла, скачанного со страницы [выпусков](https://github.com/maybepritz/zUI/releases).

**Как убедиться, что файл настоящий.** Каждый выпуск собирает GitHub Actions из открытого кода этого репозитория, вручную ничего не собирается. В описании выпуска есть SHA-256 каждого файла – сравните его со своим:

```powershell
Get-FileHash .\zUI-x86_64-pc-windows-msvc.zip
```

GitHub также подписывает подтверждение сборки: из какого коммита и какой сборкой получен файл. Проверить его можно с помощью [GitHub CLI](https://cli.github.com):

```powershell
gh attestation verify .\zUI.exe --repo maybepritz/zUI
```

Подтверждения есть у выпусков начиная с 0.3.1. Любой файл можно дополнительно проверить на [VirusTotal](https://www.virustotal.com) – только сам `zUI.exe`, без папки `runtime`, иначе в отчёт попадут предупреждения о Zapret. Пример: [проверка zUI.exe](https://www.virustotal.com/gui/file/88b1344ba011c8abdeb27cd7d4820128d2a1ee4c64a51e86ec83f76f112e6f86/detection) – 0 срабатываний из 71.

## Сообщить о проблеме

Откройте **Настройки → Помощь → Сообщить о проблеме**, сохраните или скопируйте отчёт и приложите его к [issue](https://github.com/maybepritz/zUI/issues/new). Отчёт содержит версию, результаты проверок и последние строки журнала, секреты прокси в него не попадают – но перед публикацией всё равно его просмотрите.

## Сборка из исходников

Нужны Rust stable с edition 2024, MSVC Build Tools и Windows SDK.

```powershell
git clone https://github.com/maybepritz/zUI.git
cd zUI
cargo run -p zUI --bin zUI
```

Версия для распространения и проверки проекта:

```powershell
cargo build --release --locked --target x86_64-pc-windows-msvc -p zUI --bin zUI
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo run -p z-i18n --bin check-locales --locked
```

| Crate | Что внутри |
| --- | --- |
| `crates/app` | Интерфейс на GPUI, состояние, обработчики и контроллеры |
| `crates/z-core` | Процессы, сеть, DNS, стратегии, установка и восстановление |
| `crates/z-i18n` | Каталоги Fluent, запасной язык и проверка переводов |

Подробнее: [архитектура](docs/architecture.md) · [выпуск релиза](docs/releases.md) · [переводы](docs/localization.md) · [статистика](docs/statistics.md) · [экран запуска](docs/startup.md)

## Благодарности

- [bol-van/zapret](https://github.com/bol-van/zapret) – Zapret и winws.
- [Flowseal/zapret-discord-youtube](https://github.com/Flowseal/zapret-discord-youtube) – сборка и стратегии для Windows.
- [Flowseal/tg-ws-proxy](https://github.com/Flowseal/tg-ws-proxy) – Telegram WS Proxy.
- [Zed/GPUI](https://gpui.rs) и [Longbridge/GPUI Kit](https://gpui-kit.com) – интерфейс и компоненты.
- [Lucide](https://lucide.dev) – иконки.

zUI развивается независимо от авторов Zapret и Telegram-прокси.

## Логотип

С версии 0.4.2 Pixel Z меняет цвет вместе с темой интерфейса. На панели задач и в трее Windows знак расположен на графитовом фоне. [Значок и векторные версии](docs/brand/README.md).

## Лицензия

zUI распространяется под лицензией [MIT](LICENSE). Внешние проекты – под собственными лицензиями.
