# ADR-005: Раздача APK через GitHub Releases

**Дата:** 2026-08-17  
**Статус:** Принято

## Контекст

Пользователь ставит Nonograms на свой Galaxy S25 Ultra sideload-ом, без Play. Локальный NDK/SDK на Mac нужен, чтобы *собрать* APK, но не чтобы *ставить* его каждый день.

Нужен канал: собрали на CI → скачали файл → установили. Обновления — из самого приложения. Отдельный git-репозиторий обязателен: GitHub Actions в подпапке `self/` не запускаются.

## Решение

1. Репозиторий **`RASLK/nonograms`** публичный (иначе `latest.json` с телефона не скачать без токена). Каталог `self/nonograms` в родительском git игнорируется.
2. GitHub Actions (`.github/workflows/apk.yml`) собирает signed release APK `arm64-v8a` на `ubuntu-latest` (NDK r28c, `cargo-apk`, rustup target `aarch64-linux-android`).
3. Подпись — секреты `ANDROID_KEYSTORE_BASE64` и `ANDROID_KEYSTORE_PASSWORD`. Тот же ключ, что у локального `.local/nonograms-release.keystore`.
4. Rolling GitHub Release с тегом `apk`: `nonograms.apk` + `latest.json` (`version_code` = `github.run_number`).
5. В приложении кнопка «Обновить»: HTTP GET `releases/latest/download/latest.json`, сравнение `version_code`, открытие URL APK. Установку подтверждает система (тот же signing key, больший `versionCode`).
6. Play / AAB по-прежнему не нужны для этого канала.

## Последствия

- Повседневная установка не требует Mac, NDK и USB.
- Смена keystore ломает обновления поверх установленного `app.nonograms`.
- Приватный репозиторий сломает in-app проверку без токена в приложении.
- Локальный NDK остаётся запасным путём для отладки нативной сборки.
