# ProximityCord

<img src="assets/ProximityCord.png" width="160" alt="ProximityCord">

Экспериментальная сборка на базе [Vencord](https://github.com/Vendicated/Vencord/tree/a27255465f7c22389c6347a666dce4d70153e520). Интеграции с Phoenix пока нет. Утилита Windows работает с темами и не устанавливает мод.

## Темы и плагины

Для проверки оформления скопируйте [ProximityCord.theme.css](ProximityCord.theme.css) в каталог тем Vencord или BetterDiscord, выберите тёмный режим и включите тему. В собственной сборке тот же стиль включён по умолчанию через Eclipse. Отключите Eclipse перед использованием другой темы. ReadingColumn ограничивает ширину текста сообщений до 72 знаков, QuietMotion сокращает анимации в чате. Оба включаются отдельно в Plugins.

Rust читает заголовки CSS в формате BetterDiscord. За применение стилей отвечает Vencord. Совместимость с конкретной темой зависит от разметки клиента. Плагины BetterDiscord не загружаются. Каталог плагинов Vencord остаётся на TypeScript с исходными ограничениями по платформам.

## Сборка

Нужны Git, Bash, Node 24, pnpm 12.15.0 и Rust 1.94. В подготовленной облачной среде выполните `source /workspace/activate`.

```bash
rustup target add wasm32-unknown-unknown
cargo test --locked --lib
bash build.sh
```

Сценарий получает закреплённый коммит в служебный каталог target/client и при каждом запуске обновляет там сгенерированные файлы. Изменения вносите в overlay.mjs, bridge.ts, src и файл темы. Сборка сравнивает Rust/Wasm с оригинальным разбором заголовков на семи примерах, проверяет типы и создаёт файлы разработки в target/client/dist. Для повторения анализа используйте `rust-anything analyze target/client` на чистой копии Vencord до применения overlay или `rust-anything analyze /workspace/Vencord` в облаке.

## Утилита тем

```bash
cargo run --locked -- ProximityCord.theme.css
cargo run --locked -- export target
```

Первая команда выводит метаданные JSON. Вторая сохраняет встроенную тему в существующий каталог без перезаписи. Для Windows x64 установите LLVM-MinGW с windres в PATH и выполните

```bash
rustup target add x86_64-pc-windows-gnullvm
cargo build --locked --release --target x86_64-pc-windows-gnullvm --bin proximitycord
```

Результат находится в target/x86_64-pc-windows-gnullvm/release/proximitycord.exe. Запускайте из терминала с путём к CSS или аргументами `export <каталог>`.

Код сборки распространяется по GPL-3.0-or-later. Парсер адаптирован из src/main/themes/index.ts Vencord, © 2023 BetterDiscord contributors, Vendicated and Vencord contributors, Apache-2.0 (LICENSE-themes). ProximityCord не связан с Discord.
