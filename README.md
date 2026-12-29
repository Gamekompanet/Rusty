# rusty

Браузер для Linux x86_64 на Rust, GTK 3 и WebKitGTK 4.1.

Этот репозиторий служит для публикации обновлений AppImage. Для установки скачайте [последний выпуск](https://github.com/Gamekompanet/Rusty/releases/latest) или откройте [каталог dist](dist), дайте ему право на выполнение и запустите от своего пользователя. Сохраните AppImage в папке, где у вас есть право записи.

Настройки открываются через ⚙ или Ctrl + запятая. Профиль хранится в `$XDG_DATA_HOME/rusty` или `~/.local/share/rusty`.

В дистрибутив входит [tpws](https://github.com/bol-van/zapret). Лицензия MIT находится внутри AppImage в `usr/bin/Zapret-LICENSE.txt`. Zapret отключён по умолчанию.

<img width="2560" height="1360" alt="image" src="https://github.com/user-attachments/assets/64aa403c-e390-4678-8871-2294a04f9aad" />


## Обновления

Начиная с 0.6.0 браузер проверяет обновления при запуске и затем раз в 6 часов. Кнопка «Проверить сейчас» доступна в настройках. Для загрузки нужен `/usr/bin/curl`. Автоматическую проверку можно отключить.

Браузер получает номер версии и SHA-256 из `latest.txt` в последнем стабильном выпуске GitHub Releases. Если файл выпуска недоступен, используется копия в `main/dist`. Обновление доверяет содержимому этого репозитория. Сумма SHA-256 служит для проверки целостности, отдельной цифровой подписи нет.

После проверки новая сборка заменяет текущий AppImage по тому же пути. Она будет запущена при следующем открытии. Версии 0.5.0 и старше требуют разового ручного обновления.

## Windows 10/11 x64

[Скачать общий релиз для Linux и Windows](https://github.com/Gamekompanet/Rusty/releases/latest). Для Windows нужен WebView2 Runtime; [исходники и инструкция](windows/README.md).

## Публикация обоих дистрибутивов

Каждый новый релиз vX.Y.Z содержит два файла: `rusty-X.Y.Z-x86_64.AppImage` для Linux и `rusty-X.Y.Z-windows-x86_64.exe` для Windows, плюс их манифесты SHA-256.

При выпуске новой версии обновите код Windows (версию в windows/Cargo.toml и Cargo.lock) и проверенный Linux AppImage с dist/latest.txt одним коммитом. GitHub Actions проверяет совпадение номеров версий, целостность Linux, компилирует и тестирует Windows. Если одна платформа не готова, общий релиз не публикуется. Исходный Linux 0.6.0 в этом репозитории отсутствует; workflow принимает готовый проверенный AppImage, а не компилирует его автоматически. Не заменяйте существующие стабильные версии: увеличивайте номер.

Windows 0.6.0 читает отдельный совместимый псевдоним windows-latest, который зеркало обновляет после выхода общего релиза. Linux продолжает читать latest.txt общего стабильного релиза.

## Android TV / GP OS
Rusty 0.6.5 introduces an Android APK for Android 8+ TV devices, using a native Android interface and shared Rust vault core. See [Android README](android/README.md). Every full release includes matching Linux, Windows and Android artifacts with SHA-256 manifests.

