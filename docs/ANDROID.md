# Android: поставить APK на Samsung Galaxy S25 Ultra

**Версия:** 0.3  
**Дата:** 17.08.2026  
**Статус:** рабочая инструкция. Эталонное устройство — Galaxy S25 Ultra.  
**Связанные ADR:** [004-s25-ultra](../ADR/004-s25-ultra.md), [005-github-apk](../ADR/005-github-apk.md)

---

## 1. Обычный путь (без Mac, без NDK, без кабеля)

APK собирает и подписывает **GitHub Actions**. На телефон ставится файл.

1. Откройте [последний релиз](https://github.com/RASLK/nonograms/releases/latest).
2. Скачайте `nonograms.apk`.
3. Откройте файл на телефоне. Разрешите установку из этого источника (Chrome / «Мои файлы»).
4. Готово. Кабель, `adb` и Android SDK на компьютере не нужны.

Дальше обновления: кнопка **«Обновить»** в приложении. Оно смотрит `latest.json` того же релиза. Если `versionCode` больше текущего, откроется ссылка на новый APK — скачайте и подтвердите установку. Android поставит поверх, потому что подпись та же, а `versionCode` растёт.

Первая установка с GitHub поверх локальной debug-сборки может потребовать удаления приложения: другой ключ подписи система не примет.

---

## 2. Почему локально казалось сложно

Чтобы **один раз** получить APK на Mac, нужны JDK, Android SDK, NDK r28+, rustup-target `aarch64-linux-android` и `cargo-apk`. Это разовая инфраструктура сборки, не способ ставить приложение каждый день.

Повседневный канал: скачал APK → тапнул «Установить». Сборку держит CI.

---

## 3. Что лежит в релизе

- `nonograms.apk` — `app.nonograms`, только `arm64-v8a`, 16 KiB pages, `minSdk` 26, `targetSdk` 35.
- `latest.json` — `version_code`, `version_name`, прямой URL APK. Его читает кнопка «Обновить».

`versionCode` в CI равен номеру прогона GitHub Actions (`github.run_number`). Без роста этого числа Android откажется ставить «обновление».

Подпись — один и тот же PKCS12 (секрет репозитория). Потеряли ключ — обновления того же `app.nonograms` система не примет, только новая установка после удаления.

---

## 4. Секреты GitHub

В Settings → Secrets and variables → Actions:

| Секрет | Содержимое |
|---|---|
| `ANDROID_KEYSTORE_BASE64` | keystore, прогнанный через `base64` |
| `ANDROID_KEYSTORE_PASSWORD` | пароль хранилища |

CI кладёт файл во временный `.local/ci.keystore` и задаёт `CARGO_APK_RELEASE_KEYSTORE` / `CARGO_APK_RELEASE_KEYSTORE_PASSWORD`. Они перекрывают путь в `Cargo.toml`. Keystore **не** коммитится.

Один раз с машины, где уже есть `.local/nonograms-release.keystore`:

```bash
base64 -i .local/nonograms-release.keystore | gh secret set ANDROID_KEYSTORE_BASE64
printf '%s' 'пароль-keystore' | gh secret set ANDROID_KEYSTORE_PASSWORD
```

Репозиторий публичный: иначе приложение не скачает `latest.json` без токена.

Workflow: `.github/workflows/apk.yml` (push в `main` или ручной `workflow_dispatch`). Артефакт ещё и в Actions, если релиз не создался.

---

## 5. Локальная сборка (необязательно)

Нужна, только если правите нативный код и хотите APK без ожидания CI.

```bash
cd self/nonograms
source scripts/android-env.sh
unset ANDROID_SDK_ROOT
cargo apk build -p nonograms-app --lib --target aarch64-linux-android --release
```

Выход: `target/release/apk/nonograms.apk`.

Разовая подготовка Mac: JDK 21, `android-commandlinetools`, NDK r28.2, `cargo-apk`, rustup-target `aarch64-linux-android`. Скрипт `scripts/install-android-sdk.sh`. В `PATH` должен быть rustup-`rustc`, не Homebrew: у Homebrew нет Android-target.

USB/`adb` — запасной канал, не основной:

```bash
source scripts/android-env.sh
adb install -r target/release/apk/nonograms.apk
```

Локальный release keystore: `.local/nonograms-release.keystore` (gitignore). Пароль в `Cargo.toml` только для своей машины; CI берёт пароль из секрета.

---

## 6. 16 KiB pages

S25 Ultra грузит `.so` с выравниванием 16 KiB. NDK r28+ делает это по умолчанию. В `.cargo/config.toml`:

```toml
[target.aarch64-linux-android]
rustflags = ["-C", "link-arg=-Wl,-z,max-page-size=16384"]
```

Проверка после локальной сборки:

```bash
llvm-readobj --program-headers target/aarch64-linux-android/release/libnonograms_app.so | rg 'Align|LOAD'
```

Нужно `0x4000` (16384), не `0x1000`.

---

## 7. Что умеет текущий APK

Три встроенных кроссворда, покраска / крестик / стереть, drag по линии, статус решения, проверка обновления с GitHub Releases. Домен — `nonograms-core`. Каталог-как-в-Katana и сохранения — следующие задачи бэклога.
