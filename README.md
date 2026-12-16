# ProximityCord

<img src="assets/ProximityCord.png" width="160" alt="ProximityCord">

**Studio** — редактор темы Eclipse и проверка версии Phoenix на Rust для Windows x64. Отдельная экспериментальная сборка [Vencord](https://github.com/Vendicated/Vencord/tree/a27255465f7c22389c6347a666dce4d70153e520) предназначена для классического клиента Discord.

## Работа со Studio

1. Откройте `ProximityCord-Studio.exe`. Задайте яркость фона и радиус кнопок. Образец справа показывает часть изменений.
2. Выберите дополнительные правила для чата. ReadingColumn ограничивает ширину текста, QuietMotion сокращает анимации, CodeWrap переносит строки кода, FocusLinks подчёркивает ссылки.
3. Укажите существующий каталог тем BetterDiscord или Vencord и нажмите «Сохранить CSS». Studio создаст `ProximityCord.theme.css`. Существующий файл сохранится без изменений. Для повторного экспорта переименуйте его или выберите другую папку.
4. В клиенте включите тёмный режим и выберите тему. В собственной классической сборке отключите встроенный Eclipse перед включением экспортированной темы.

Для просмотра имени, автора и описания сторонней темы перетащите CSS размером до 4 МиБ в окно. Studio читает заголовок, не исполняет стили и не загружает внешние ресурсы. Импорт настроек из произвольного CSS не поддерживается.

### Проверка Phoenix

Распакуйте архив и перетащите каталог с `Discord.exe` и `discord-packaging.json` в окно. Studio сверяет поля упаковки и SHA-256 исполняемого файла с предоставленным образцом Stable 2.0.101652. Проверка не подтверждает происхождение программы или совместимость с модами. Клиент не запускается и не изменяется.

В этой версии нет установки мода в Phoenix. В полученном архиве нет исходников или SDK расширений. [Экспериментальная ветка Vencord](https://github.com/Vendicated/Vencord/pull/4893) не вошла в основную версию. Для нативного интерфейса Phoenix требуется отдельная реализация плагинов и оформления. CSS и плагины классического клиента там не работают автоматически.

## Сборка

В облачной среде выполните `source /workspace/activate` в терминале сборки. Нужны Rust 1.94, Git, Bash, Node 24, pnpm 12.15.0. Для Windows дополнительно требуются LLVM-MinGW с windres и GNU objdump.

```bash
rustup target add wasm32-unknown-unknown x86_64-pc-windows-gnullvm
cargo test --locked
bash check-windows.sh
bash build.sh
```

Сценарий проверки Windows создаёт Studio, консольную утилиту и SHA256SUMS в target/x86_64-pc-windows-gnullvm/release. Проверяет формат, ресурсы и отсутствие зависимости от libunwind.dll. Для запуска Studio требуется графическая среда с OpenGL. Примеры запуска утилиты.

```bash
cargo run --locked -- ProximityCord.theme.css
cargo run --locked -- export target
cargo run --locked -- verify /path/to/phoenix-2.0.101652
```

Сценарий build.sh получает закреплённый коммит в служебный каталог target/client и при каждом запуске обновляет там сгенерированные файлы. Меняйте overlay.mjs, bridge.ts, src, styles и файл темы. Сборка сравнивает Rust/Wasm с оригинальным разбором заголовков на семи примерах, проверяет типы и создаёт файлы разработки в target/client/dist. Для анализа выполните `rust-anything analyze /workspace/Vencord` на чистой копии Vencord.

Каталог Vencord остаётся на TypeScript с исходными ограничениями по платформам. За применение стилей отвечает Vencord. Совместимость с конкретной темой зависит от разметки клиента. Плагины BetterDiscord не загружаются.

Код сборки распространяется по GPL-3.0-or-later. Парсер адаптирован из src/main/themes/index.ts Vencord, © 2023 BetterDiscord contributors, Vendicated and Vencord contributors, Apache-2.0 (LICENSE-themes). ProximityCord не связан с Discord.
