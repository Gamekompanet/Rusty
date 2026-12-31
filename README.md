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

## Закладки в 0.6.7

Нажмите ☆, чтобы сохранить страницу. В редакторе можно изменить название и адрес. ★ показывает, что страница уже сохранена.

- В Windows нажмите Ctrl+D или откройте меню «…» на плитке.
- На Android TV нажмите OK для перехода или удерживайте OK для редактирования.
- В Linux нажмите звезду и выберите сохранённую страницу из списка. Чтобы добавить другой адрес, выберите «+ Новая закладка».

## Автоматическая публикация

После обновления основной ветки GitHub Actions собирает AppImage, EXE и APK. Для нового выпуска поднимите версии в манифестах и файлах блокировки Cargo всех трёх платформ, а также в AndroidManifest.xml и MainActivity.java. Модуль GTK пересобирается поверх проверенной базы Linux 0.6.6. Пока база допускает номер из пяти символов вида X.Y.Z.

Для стабильного APK используются секреты Actions `RUSTY_ANDROID_KEYSTORE_BASE64` (исходный PKCS12 в Base64 с псевдонимом rusty-android) и `RUSTY_ANDROID_KEYSTORE_PASSWORD`. Значения должны храниться только в защищённом хранилище. Допустим и заранее подписанный APK нужной версии в dist. Проверка сверяет сертификат с предыдущим выпуском.

Если нет ключа подписи для новой версии Android TV, GitHub публикует стабильные сборки Linux и Windows вместе с последним проверенным APK и его прежним манифестом. Номер версии Android указан в описании релиза. Сборка для эмулятора остаётся в Actions. Стабильные обновления Linux и Android читают манифесты последнего стабильного релиза, Windows использует зеркало windows-latest.

## Android TV / GP OS
Rusty 0.6.5 introduces an Android APK for Android 8+ TV devices, using a native Android interface and shared Rust vault core. See [Android README](android/README.md). Every full release includes matching Linux, Windows and Android artifacts with SHA-256 manifests.

